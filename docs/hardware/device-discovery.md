# USB discovery · 2026-12-31

The Flipper appeared as USB CDC 0483:5740. VID/PID alone also matches other STM32 devices. The runner checks the serial prefix and selects a unique port or requires DEVICE. The name does not authenticate the board.

A 0660 serial node without a matching group or ACL blocked the first attempt. An operator-granted ACL restored RPC access without a system configuration change. Target F7 reported official 1.0.1, commit fe424061, API 73.0. The SD was mounted and the loader idle. Raw USB identity and machine-specific transcripts stay local.

## Repeat read-only discovery

In the development shell run the following. udevadm comes from the host's udev installation. The flake adds usbutils and acl to the previous shell. Cargo.lock supplies the optional serial dependencies.

```sh
lsusb -d 0483:5740
ls -l /dev/serial/by-id /dev/ttyACM*
id
getfacl /dev/ttyACM0
make device-info DEVICE=/dev/ttyACM0
make device-check API73_APP=counter DEVICE=/dev/ttyACM0
```

For a one-session grant, after checking the device identity, an administrator can run `sudo setfacl -m u:"$USER":rw /dev/ttyACM0` in their own terminal. Disconnecting and replugging normally recreates the device node. To remove only this temporary grant on the same node use `sudo setfacl -x u:"$USER" /dev/ttyACM0`. Do not grant world write access. Close qFlipper or any other serial session before starting RPC.

## Proposed NixOS configuration

For a NixOS host, merge the following into its system configuration with administrator approval. This group is specific to the runner. The [NixOS udev module](https://github.com/NixOS/nixpkgs/blob/d7600c775f877cd87b4f5a831c28aa94137377aa/nixos/modules/services/hardware/udev.nix) emits extraRules as 99-local.rules. Group ownership avoids relying on an earlier seat ACL rule.

```nix
{
  users.groups.fapper = {};
  users.users.runner.extraGroups = [ "fapper" ];
  services.udev.extraRules = ''
    SUBSYSTEM=="tty", KERNEL=="ttyACM*", ATTRS{idVendor}=="0483", ATTRS{idProduct}=="5740", ATTRS{serial}=="flip_*", GROUP="fapper", MODE="0660"
  '';
}
```

After an administrator applies the configuration, log in again, reconnect USB, and check group membership and the actual node permissions. This configuration is proposed and untested on NixOS. A Nix dev shell alone cannot confer device access.
