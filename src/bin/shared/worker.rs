//! Private request/reply pipe for the local supervisor. No script evaluation.
use super::*;
use std::io::{BufRead, Write};

impl Session {
    pub(super) fn worker(&mut self) -> Result<()> {
        let file = env::args().nth(2).context("reviewed package required")?;
        let digest = env::args().nth(3).context("expected SHA-256 required")?;
        let meta = std::process::Command::new("python3")
            .args([
                "scripts/check_fap.py",
                &file,
                "target/api_symbols.csv",
                "--json",
            ])
            .output()?;
        ensure!(meta.status.success(), "inspection failed");
        ensure!(!self.busy()?, "loader busy");
        self.unlocked()?;
        let path = self.upload("test", &file, Some(&digest))?;
        println!("READY");
        let mut running = false;
        for line in std::io::stdin().lock().lines() {
            let line = line?;
            let (op, arg) = line.split_once(' ').unwrap_or((&line, ""));
            match op {
                "launch" if !running => {
                    let args = match arg {
                        "bridge" => "RPC",
                        "" | "double" | "stuck" | "shift" | "glyph" | "selection" | "back"
                        | "early" | "initial" | "missing" => arg,
                        _ => bail!("unknown launch mode"),
                    };
                    self.launch_args(&path, args)?;
                    running = true;
                    self.call(GuiStartScreenStreamRequest(Default::default()))?;
                }
                "frame" if running => {
                    if !self.busy()? {
                        println!("unexpected exit");
                        bail!("unexpected exit");
                    }
                    if let Some(raw) = self.frame.take() {
                        print!("FRAME ");
                        for byte in normalize(&raw) {
                            print!("{byte:02x}");
                        }
                        println!();
                    }
                }
                "key" | "short" | "long" if running => {
                    let key = match arg {
                        "ok" => Button::Ok,
                        "back" => Button::Back,
                        "up" => Button::Up,
                        "down" => Button::Down,
                        "left" => Button::Left,
                        "right" => Button::Right,
                        _ => bail!("unknown button"),
                    };
                    let kind = match op {
                        "short" => Some(gui::InputType::Short),
                        "long" => Some(gui::InputType::Long),
                        _ => None,
                    };
                    self.key(key, kind)?;
                }
                "send" if running && arg.len() <= 16 => {
                    if !self.busy()? {
                        println!("unexpected exit");
                        bail!("unexpected exit");
                    }
                    self.frame = None;
                    if let Err(error) =
                        self.call(AppDataExchangeRequest(app::DataExchangeRequest {
                            data: arg.as_bytes().to_vec(),
                        }))
                    {
                        println!("exchange failed: {error}");
                        return Err(error);
                    }
                }
                "status" => {
                    if self.busy()? {
                        println!("BUSY");
                    } else if running {
                        self.call(GuiStopScreenStreamRequest(Default::default()))?;
                        running = false;
                        self.frame = None;
                    }
                }
                "done" if !running => {
                    ensure!(!self.busy()?, "loader occupied");
                    return Ok(());
                }
                _ => bail!("invalid worker command or lifecycle"),
            }
            println!("OK");
            std::io::stdout().flush()?;
        }
        bail!("supervisor disconnected")
    }
}
