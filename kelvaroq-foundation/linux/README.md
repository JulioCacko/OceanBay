# Proton launcher (experimental)

The Windows launcher and engine have Wine compatibility code. Their operation
under Proton has not yet been verified. The launcher targets .NET Framework
4.8 and WPF, so a working Windows desktop runtime in the prefix is required.

Place `linux/` beside the packaged launcher. Install umu-launcher and choose a
Proton installation and a dedicated prefix:

```sh
PROTONPATH=/path/to/Proton WINEPREFIX=/path/to/oceanbay-prefix bash linux/run-launcher.sh
```

The wrapper defaults to `OceanBay.exe` beside `linux/`; set
`OCEANBAY_LAUNCHER` to override the path. It does not install components,
change graphics settings, or claim compatibility. Test actual launcher and
gameplay behavior on Linux before distributing a Linux release.
