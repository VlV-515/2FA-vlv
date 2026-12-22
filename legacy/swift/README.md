# 2FA-vlv 1.0.0 (Swift)

Last Swift version, kept for reference and not maintained. It is also the Git tag `v1.0.0`. Version 2 is written in Rust at the root of this repository.

```sh
swift build
swift test
./scripts/package-app.sh
```

The last command writes the app to `legacy/swift/dist`. Both versions share the vault, the Keychain item and the preferences, so do not run them at the same time.
