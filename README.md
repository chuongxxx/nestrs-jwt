# nestrs-jwt

JWT service registration for Nest Rust.

[Workspace and examples](../../README.md)

## Module imports

Use `#[Module(imports = [JwtModule])]` to inject an unconfigured `JwtService` and
supply keys per sign/verify call. No signing secret is installed by the bare import.
For a module-level secret or key supplier, use `JwtModule::register(options)` in
the same `imports` list instead.
