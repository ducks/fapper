//! Explicitly selected Linux hardware runner. Only open enumerated F7 CDC ports.
use anyhow::{Context, Result, bail, ensure};
use flipper_rpc::{
    proto::{
        Main,
        main::Content::{self, *},
        storage,
    },
    transport::{TransportRaw, serial::rpc::SerialRpcTransport},
};
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[path = "shared/worker.rs"]
mod worker;
fn select(mut ports: Vec<PathBuf>, choice: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(path) = choice {
        let path = path.canonicalize()?;
        ensure!(
            ports.contains(&path),
            "DEVICE is not an enumerated Flipper CDC port"
        );
        return Ok(path);
    }
    ensure!(
        ports.len() == 1,
        "expected one Flipper, found {ports:?}. Set DEVICE=/dev/ttyACM…"
    );
    Ok(ports.pop().unwrap())
}
fn discover() -> Result<PathBuf> {
    let mut ports = vec![];
    for entry in fs::read_dir("/sys/class/tty")? {
        let tty = entry?.path();
        if !tty
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("ttyACM")
        {
            continue;
        }
        let usb = tty.join("device/..");
        let field = |key: &str| {
            fs::read_to_string(usb.join(key))
                .unwrap_or_default()
                .trim()
                .to_owned()
        };
        if field("idVendor") == "0483"
            && field("idProduct") == "5740"
            && field("serial").starts_with("flip_")
        {
            let path = Path::new("/dev").join(tty.file_name().unwrap());
            eprintln!("0483:5740 {} {}", field("product"), path.display());
            ports.push(path);
        }
    }
    select(
        ports,
        env::var_os("DEVICE")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from),
    )
}

struct Session {
    rpc: SerialRpcTransport,
    id: u32,
    frame: Option<Vec<u8>>,
}
impl Session {
    fn receive(&mut self) -> Result<Vec<Content>> {
        let mut result = vec![];
        let start = Instant::now();
        loop {
            ensure!(start.elapsed() < Duration::from_secs(12), "RPC deadline");
            let msg = self.rpc.receive_raw()?;
            if let Some(AppDataExchangeRequest(ref packet)) = msg.content {
                println!("EVENT {:?}", packet.data);
            }
            if let Some(GuiScreenFrame(f)) = msg.content {
                ensure!(
                    f.orientation == 0 && f.data.len() == 1024,
                    "expected horizontal F7 frame"
                );
                self.frame = Some(f.data);
                continue;
            }
            if msg.command_id != self.id {
                continue;
            }
            result.push(msg.content.context("missing RPC response")?);
            if !msg.has_next {
                return Ok(result);
            }
        }
    }
    fn call(&mut self, c: Content) -> Result<Vec<Content>> {
        self.id += 1;
        self.rpc.send_raw(Main {
            command_id: self.id,
            content: Some(c),
            ..Default::default()
        })?;
        self.receive()
    }
    fn busy(&mut self) -> Result<bool> {
        match self
            .call(AppLockStatusRequest(Default::default()))?
            .as_slice()
        {
            [AppLockStatusResponse(status)] => Ok(status.locked),
            _ => bail!("unexpected loader status"),
        }
    }
    fn info(&mut self, api73: bool) -> Result<bool> {
        let mut fields = BTreeMap::new();
        for item in self.call(SystemDeviceInfoRequest(Default::default()))? {
            if let SystemDeviceInfoResponse(v) = item {
                if matches!(
                    v.key.as_str(),
                    "hardware_target"
                        | "firmware_version"
                        | "firmware_api_major"
                        | "firmware_api_minor"
                        | "firmware_origin_fork"
                        | "firmware_commit"
                ) {
                    fields.insert(v.key, v.value);
                }
            }
        }
        for (k, v) in &fields {
            println!("{k}={v}");
        }
        let value = |key: &str| fields.get(key).map(String::as_str).unwrap_or("");
        let compatible = value("hardware_target") == "7"
            && if api73 {
                value("firmware_api_major") == "73"
                    && value("firmware_api_minor") == "0"
                    && value("firmware_version") == "1.0.1"
                    && value("firmware_commit") == "fe424061"
            } else {
                value("firmware_origin_fork") == "Official"
                    && value("firmware_commit") == "9e810dc3"
                    && value("firmware_version") == "1.5.1"
                    && value("firmware_api_major") == "88"
                    && value("firmware_api_minor") == "2"
            };
        match self
            .call(StorageInfoRequest(storage::InfoRequest {
                path: "/ext".into(),
            }))?
            .as_slice()
        {
            [StorageInfoResponse(info)] => {
                println!("sd_free={} sd_total={}", info.free_space, info.total_space)
            }
            _ => bail!("no external storage information"),
        }
        println!("loader_busy={}", self.busy()?);
        Ok(compatible)
    }
    fn stat(&mut self, path: &str) -> Result<Option<storage::File>> {
        use flipper_rpc::{
            error::Error::Rpc,
            rpc::error::{Error::StorageError, StorageError::NotFound},
        };
        match self.call(StorageStatRequest(storage::StatRequest {
            path: path.into(),
        })) {
            Err(e) if matches!(e.downcast_ref(), Some(Rpc(StorageError(NotFound)))) => Ok(None),
            other => match other?.as_slice() {
                [StorageStatResponse(r)] => Ok(Some(r.file.clone().context("empty stat")?)),
                _ => bail!("unexpected storage stat"),
            },
        }
    }
    fn unlocked(&mut self) -> Result<()> {
        use flipper_rpc::{
            error::Error::Rpc,
            rpc::error::{CommandError::Unknown, Error::CommandError},
        };
        // In 1.5.1 desktop_is_locked returns OK for locked and ERROR for unlocked.
        match self.call(DesktopIsLockedRequest(Default::default())) {
            Err(e) if matches!(e.downcast_ref(), Some(Rpc(CommandError(Unknown)))) => Ok(()),
            Err(e) => Err(e),
            Ok(_) => bail!("desktop locked, unlock on the device"),
        }
    }
    fn install(&mut self, variant: Option<&str>) -> Result<String> {
        let name = variant.unwrap_or("counter");
        let filename = format!("target/api73/{name}.fap");
        let file = if variant.is_some() {
            ensure!(
                std::process::Command::new("python3")
                    .args(["scripts/check_fap.py", &filename, "target/api73.csv"])
                    .status()?
                    .success(),
                "API 73 inspection failed"
            );
            filename.as_str()
        } else {
            "target/fapper.fap"
        };
        self.upload(name, file, None)
    }
    fn upload(&mut self, name: &str, file: &str, digest: Option<&str>) -> Result<String> {
        const DIR: &str = "/ext/apps/Fapper";
        let bytes = fs::read(file)?;
        let sha = std::process::Command::new("sha256sum").arg(file).output()?;
        ensure!(sha.status.success(), "cannot hash package");
        if let Some(expected) = digest {
            ensure!(
                expected.len() == 64 && sha.stdout.starts_with(expected.as_bytes()),
                "package changed"
            );
        }
        let hash = std::str::from_utf8(&sha.stdout)?
            .get(..16)
            .context("invalid hash")?;
        let path = format!("{DIR}/{name}-{hash}.fap");
        if let Some(dir) = self.stat(DIR)? {
            ensure!(dir.r#type == 1, "destination is not a directory");
        } else {
            self.call(StorageMkdirRequest(storage::MkdirRequest {
                path: DIR.into(),
            }))?;
        }
        if let Some(file) = self.stat(&path)? {
            ensure!(
                file.r#type == 0 && file.size as usize == bytes.len(),
                "existing destination conflict, leaving untouched"
            );
        } else {
            self.id += 1;
            let mut chunks = bytes.chunks(512).peekable();
            while let Some(chunk) = chunks.next() {
                let request = storage::WriteRequest {
                    path: path.clone(),
                    file: Some(storage::File {
                        data: chunk.to_vec(),
                        ..Default::default()
                    }),
                };
                self.rpc.send_raw(Main {
                    command_id: self.id,
                    has_next: chunks.peek().is_some(),
                    content: Some(StorageWriteRequest(request)),
                    ..Default::default()
                })?;
            }
            self.receive()
                .context("write failed, inspect partial file manually")?;
        }
        let mut copy = Vec::new();
        for response in self.call(StorageReadRequest(storage::ReadRequest {
            path: path.clone(),
        }))? {
            let StorageReadResponse(r) = response else {
                bail!("unexpected file response")
            };
            copy.extend(r.file.context("missing file chunk")?.data);
        }
        ensure!(copy == bytes, "readback mismatch, refusing launch");
        println!("verified {path} ({} bytes)", copy.len());
        Ok(path)
    }

    fn launch(&mut self, path: &str) -> Result<()> {
        self.launch_args(path, "")
    }
    fn launch_args(&mut self, path: &str, args: &str) -> Result<()> {
        ensure!(
            !self.busy()?,
            "loader busy, close the foreground app manually"
        );
        self.frame = None;
        self.call(AppStartRequest(app::StartRequest {
            name: path.into(),
            args: args.into(),
        }))?;
        ensure!(self.busy()?, "loader did not remain active");
        Ok(())
    }
    fn press(&mut self, button: Button) -> Result<()> {
        self.key(button, None)
    }
    fn key(&mut self, button: Button, middle: Option<gui::InputType>) -> Result<()> {
        ensure!(self.busy()?, "application exited before input");
        let key = match button {
            Button::Ok => gui::InputKey::Ok,
            Button::Back => gui::InputKey::Back,
            Button::Up => gui::InputKey::Up,
            Button::Down => gui::InputKey::Down,
            Button::Left => gui::InputKey::Left,
            Button::Right => gui::InputKey::Right,
        };
        self.frame = None;
        for kind in [
            Some(gui::InputType::Press),
            middle,
            Some(gui::InputType::Release),
        ]
        .into_iter()
        .flatten()
        {
            self.call(GuiSendInputEventRequest(gui::SendInputEventRequest {
                key: key.into(),
                r#type: kind.into(),
            }))?;
        }
        Ok(())
    }
    fn screen(&mut self, expected: &Frame, dir: &Path, source: &str) -> Result<()> {
        let start = Instant::now();
        let mut last = None;
        loop {
            ensure!(self.busy()?, "app exited during screen assertion");
            if let Some(raw) = self.frame.take() {
                let pixels = normalize(&raw);
                let equal = pixels == expected.0;
                last = Some((raw, pixels));
                if equal {
                    break;
                }
            }
            if start.elapsed() >= Duration::from_secs(3) {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        let (raw, pixels) = last.context("no screen received within deadline")?;
        fs::create_dir_all(dir)?;
        fs::write(dir.join("capture.bin"), raw)?;
        compare(dir, &expected.0, &pixels, source)
    }

    fn cycle(&mut self, path: &str, dir: &Path, source: &str) -> Result<()> {
        let mut state = Counter::default();
        for step in replay::steps() {
            match step {
                Step::Launch => {
                    self.launch(path)?;
                    self.call(GuiStartScreenStreamRequest(Default::default()))?;
                }
                Step::Press(key) => {
                    self.press(key)?;
                    state.press(key);
                }
                Step::Screen(count) => {
                    ensure!(state.count() == count, "fixture diverged");
                    let mut expected = Frame::default();
                    state.render(&mut expected);
                    self.screen(&expected, &dir.join(format!("count-{count}")), source)?;
                }
                Step::Exited => self.wait_exit()?,
            }
        }
        Ok(())
    }
    #[cfg(feature = "navigation")]
    fn navigation(&mut self, path: &str, dir: &Path) -> Result<()> {
        use Button::{Back, Down, Ok as Select, Up};
        let mut state = fapper::navigation::Navigation::default();
        self.launch(path)?;
        self.call(GuiStartScreenStreamRequest(Default::default()))?;
        for (label, key) in [
            ("menu", None),
            ("focus", Some(Down)),
            ("diagnostics", Some(Select)),
            ("counter-focus", Some(Up)),
            ("detail", Some(Select)),
            ("increment", Some(Select)),
            ("return", Some(Back)),
        ] {
            if let Some(button) = key {
                self.press(button)?;
                state.press(button);
            }
            let mut expected = Frame::default();
            state.render(&mut expected);
            self.screen(&expected, &dir.join(label), "usb-rpc")?;
        }
        self.press(Back)?;
        self.wait_exit()
    }
    fn wait_exit(&mut self) -> Result<()> {
        let start = Instant::now();
        while self.busy()? {
            ensure!(
                start.elapsed() < Duration::from_secs(5),
                "loader still busy after Back"
            );
            std::thread::sleep(Duration::from_millis(40));
        }
        self.call(GuiStopScreenStreamRequest(Default::default()))?;
        self.frame = None;
        Ok(())
    }
}
use fapper::{Button, Counter, Frame};
use flipper_rpc::proto::{app, gui};
#[path = "shared/replay.rs"]
mod replay;
use replay::Step;

fn normalize(raw: &[u8]) -> [u8; 1024] {
    let mut xbm = [0; 1024];
    for y in 0..64 {
        for x in 0..128 {
            let bit = (raw[y / 8 * 128 + x] >> (y % 8)) & 1;
            xbm[y * 16 + x / 8] |= bit << (x % 8);
        }
    }
    xbm
}
fn compare(dir: &Path, expected: &[u8; 1024], actual: &[u8; 1024], source: &str) -> Result<()> {
    let diff: [u8; 1024] = std::array::from_fn(|i| expected[i] ^ actual[i]);
    let count: u32 = diff.iter().map(|b| b.count_ones()).sum();
    for (label, data) in [
        ("expected", expected),
        ("actual", actual),
        ("difference", &diff),
    ] {
        let mut pbm = b"P4\n128 64\n".to_vec();
        pbm.extend(data.iter().map(|b| b.reverse_bits()));
        fs::write(dir.join(format!("{label}.pbm")), pbm)?;
    }
    fs::write(
        dir.join("comparison.json"),
        format!(
            r#"{{"source":"{source}","width":128,"height":64,"different_pixels":{count},"exact":{}}}"#,
            count == 0
        ),
    )?;
    ensure!(count == 0, "{count} differing pixels at {}", dir.display());
    Ok(())
}

fn main() -> Result<()> {
    let op = env::args().nth(1).context("operation required")?;
    let port = discover()?;
    let rpc = SerialRpcTransport::new(port.to_str().unwrap()).with_context(|| {
        format!(
            "cannot start RPC on {}. Check read/write ACL and close serial clients",
            port.display()
        )
    })?;
    let mut session = Session {
        rpc,
        id: 0,
        frame: None,
    };
    let variant = env::var("API73_APP").ok();
    if let Some(v) = variant.as_deref() {
        ensure!(
            matches!(v, "counter" | "navigation" | "metrics"),
            "unknown API 73 variant"
        );
        ensure!(
            v == "counter"
                || (cfg!(feature = "navigation") && v == "navigation" && op == "test-hardware")
                || matches!(
                    op.as_str(),
                    "device-info" | "device-check" | "install" | "launch"
                ),
            "replay requires counter or a navigation-enabled test build"
        );
    }
    let compatible = session.info(variant.is_some())?;
    if op == "device-info" {
        return Ok(());
    }
    ensure!(
        compatible,
        "device must match selected F7 package (default 88.2, API73_APP 73.0 on official 1.0.1)"
    );
    if op == "latency" {
        for _ in 0..30 {
            let start = Instant::now();
            ensure!(!session.busy()?, "loader occupied");
            println!("idle_rpc_us={}", start.elapsed().as_micros());
        }
        return Ok(());
    }
    if op == "health" {
        let start = Instant::now();
        while session.busy()? {
            ensure!(start.elapsed() < Duration::from_secs(6), "still busy");
            std::thread::sleep(Duration::from_millis(100));
        }
        println!("idle");
        return Ok(());
    }
    if op == "worker" {
        ensure!(variant.is_none(), "worker requires API 88.2");
        return session.worker();
    }
    if op == "device-check" {
        return Ok(());
    }
    ensure!(
        matches!(
            op.as_str(),
            "install" | "launch" | "test-hardware" | "benchmark-hardware"
        ),
        "unknown command"
    );
    let cycles = match op.as_str() {
        "test-hardware" => 2,
        "benchmark-hardware" => env::var("CYCLES")
            .ok()
            .filter(|v| !v.is_empty())
            .unwrap_or("10".into())
            .parse::<usize>()?,
        _ => 1,
    };
    ensure!([1, 2, 10, 50, 100].contains(&cycles), "unsupported CYCLES");
    ensure!(!session.busy()?, "loader busy, refusing deployment");
    session.unlocked()?;
    let path = session.install(variant.as_deref())?;
    if op == "install" {
        return Ok(());
    }
    if op == "launch" {
        return session.launch(&path);
    }
    let run = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis();
    let root = PathBuf::from(format!("artifacts/framebuffer/{run}"));
    fs::create_dir_all("artifacts/hardware")?;
    let mut log = fs::File::create_new(format!("artifacts/hardware/{run}.csv"))?;
    use std::io::Write;
    writeln!(log, "cycle,host_cycle_us,result")?;
    for n in 1..=cycles {
        let start = Instant::now();
        println!("starting cycle {n}/{cycles}");
        let dir = root.join(n.to_string());
        #[cfg(feature = "navigation")]
        let result = if variant.as_deref() == Some("navigation") {
            session.navigation(&path, &dir)
        } else {
            session.cycle(&path, &dir, "usb-rpc")
        };
        #[cfg(not(feature = "navigation"))]
        let result = session.cycle(&path, &dir, "usb-rpc");
        writeln!(
            log,
            "{n},{},{}",
            start.elapsed().as_micros(),
            if result.is_ok() { "pass" } else { "fail" }
        )?;
        if let Err(ref err) = result {
            fs::write(
                format!("artifacts/hardware/{run}-failure.txt"),
                format!("cycle {n}: {err:#}"),
            )?;
        }
        result.with_context(|| {
            format!("cycle {n} failed, inspect device manually before resuming")
        })?;
        println!("cycle {n}/{cycles} passed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_implicit_choice() {
        assert!(select(vec![], None).is_err());
        assert!(select(vec!["a".into(), "b".into()], None).is_err());
        assert_eq!(select(vec!["a".into()], None).unwrap(), PathBuf::from("a"));
    }
    #[test]
    fn page_orientation() {
        let mut raw = [0; 1024];
        raw[0] = 0x81;
        raw[128 + 13] = 2;
        raw[1023] = 128;
        let actual = normalize(&raw);
        let mut expected = [0; 1024];
        expected[0] = 1;
        expected[7 * 16] = 1;
        expected[9 * 16 + 1] = 32;
        expected[1023] = 128;
        assert_eq!(actual, expected);
    }
    #[test]
    fn synthetic_parity_and_single_bit() {
        let mut frame = Frame::default();
        Counter::default().render(&mut frame);
        let mut pages = [0; 1024];
        for (i, b) in frame.0.iter().enumerate() {
            for bit in 0..8 {
                if b & (1 << bit) != 0 {
                    let pixel = i * 8 + bit;
                    pages[(pixel / 1024) * 128 + pixel % 128] |= 1 << ((pixel / 128) % 8);
                }
            }
        }
        let save = env::var_os("FAPPER_SAVE_SYNTHETIC").is_some();
        let dir = if save {
            PathBuf::from("artifacts/framebuffer/synthetic-one-bit")
        } else {
            env::temp_dir().join(format!("fapper-{}", std::process::id()))
        };
        fs::create_dir_all(&dir).unwrap();
        compare(&dir, &frame.0, &normalize(&pages), "synthetic").unwrap();
        pages[0] ^= 1;
        assert!(compare(&dir, &frame.0, &normalize(&pages), "synthetic").is_err());
        assert!(
            fs::read_to_string(dir.join("comparison.json"))
                .unwrap()
                .contains("\"different_pixels\":1")
        );
        if !save {
            fs::remove_dir_all(dir).unwrap();
        }
    }
}

#[test]
fn rpc_over_pseudoterminal() -> Result<()> {
    use serialport::{SerialPort, TTYPort};
    let (mut a, mut b) = TTYPort::pair()?;
    for port in [&mut a, &mut b] {
        port.set_timeout(Duration::from_secs(2))?;
    }
    let mut host = Session {
        rpc: SerialRpcTransport::from_port(Box::new(a))?,
        id: 0,
        frame: None,
    };
    let mut peer = SerialRpcTransport::from_port(Box::new(b))?;
    let worker = std::thread::spawn(move || -> Result<()> {
        let mut running = false;
        let mut count = 0;
        let mut pending = false;
        let mut stop = false;
        while !stop {
            let req = peer.receive_raw()?;
            let content = match req.content.context("request")? {
                AppStartRequest(_) => {
                    running = true;
                    Empty(Default::default())
                }
                AppLockStatusRequest(_) => {
                    AppLockStatusResponse(app::LockStatusResponse { locked: running })
                }
                GuiStartScreenStreamRequest(_) => {
                    pending = true;
                    Empty(Default::default())
                }
                GuiStopScreenStreamRequest(_) => {
                    stop = true;
                    Empty(Default::default())
                }
                GuiSendInputEventRequest(event) => {
                    if event.r#type == 0 {
                        match event.key {
                            4 => {
                                count += 1;
                                pending = true
                            }
                            5 => running = false,
                            _ => bail!("unexpected input"),
                        }
                    }
                    Empty(Default::default())
                }
                _ => bail!("unexpected RPC"),
            };
            if pending {
                let mut app = Counter::default();
                for _ in 0..count {
                    app.press(Button::Ok);
                }
                let mut f = Frame::default();
                app.render(&mut f);
                let mut pages = vec![0; 1024];
                for (x, byte) in pages.iter_mut().enumerate() {
                    for row in 0..8 {
                        *byte |=
                            ((f.0[x / 128 * 128 + row * 16 + (x % 128) / 8] >> (x % 8)) & 1) << row;
                    }
                }
                peer.send_raw(Main {
                    content: Some(GuiScreenFrame(gui::ScreenFrame {
                        orientation: 0,
                        data: pages,
                    })),
                    ..Default::default()
                })?;
                pending = false;
            }
            peer.send_raw(Main {
                command_id: req.command_id,
                content: Some(content),
                ..Default::default()
            })?;
        }
        ensure!(count == 3 && !running, "fixture incomplete");
        // Keep the peer alive until the host consumes the final reply.
        let _ = peer.receive_raw();
        Ok(())
    });
    let save = env::var_os("FAPPER_SAVE_SYNTHETIC").is_some();
    let path = if save {
        PathBuf::from("artifacts/framebuffer/synthetic-pty")
    } else {
        env::temp_dir().join(format!("fapper-pty-{}", std::process::id()))
    };
    let result = host.cycle("/fixture", &path, "synthetic-pty");
    drop(host);
    worker.join().unwrap()?;
    result?;
    if !save {
        fs::remove_dir_all(path)?;
    }
    Ok(())
}
