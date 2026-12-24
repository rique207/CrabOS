# Build and test CrabOS

Use an isolated, disposable Ubuntu x86-64 runner with root access. The scripts mount proc, sys and dev inside a Debian chroot. Start in a fresh checkout with at least 16 GB free.

1. Install the host packages listed in [the build workflow](.github/workflows/gnome.yml).
   Install a current stable Rust toolchain, then run `cargo build --manifest-path gnome/Cargo.toml --release -j2` to build the desktop, icon importer and cursor compiler.
2. Run `sudo bash gnome/base.sh` once. It bootstraps Debian 13, installs the GNOME session, hardware support and the installer, builds the password dictionary and registers Flathub.
3. Run `sudo bash gnome/image.sh`. This applies the CrabOS configuration and builds the BIOS and UEFI hybrid ISO. The compression step is CPU intensive.
4. Run `sha256sum -c SHA256SUMS`. Debian security updates are resolved at build time, so separate builds can have different checksums.
5. For integration testing install the packages from [the test workflow](.github/workflows/install-test.yml) and run `sudo /usr/bin/python3 qa/install.py bios` followed by `sudo /usr/bin/python3 qa/install.py uefi`. These tests require KVM, create disposable virtual disks and save screenshots in `shots/`. Archive the first set before the second run. The BIOS test downloads and verifies optional artwork on the host and presents the files via QEMU fw_cfg. The UEFI test uses only the ISO. The OCR and mouse coordinates target the English live session.

To test another Actions build, update both run IDs in the test workflow. Check the image checksum, the installer summary, the cold boot without installation media and the settings window in both guests. Validate actual hardware separately, including network, audio, suspend, screen scaling and graphics fallback.
