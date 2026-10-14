# DDD
A Rust library for Domain-Driven Design.

## Mandatory Quality Gates
- Ensure no warnings and errors for building by running `cargo build --all-features --all-targets`
- Ensure all unit tests pass by running `cargo test --all-features --all-targets`
- Ensure no warnings and errors for formatting by running `cargo fmt --all -- --check`
- Ensure no warnings and errors for clippy by running by running `cargo clippy --all-features --all-targets -- -D warnings`
- Must resolve every error and warning before continuing

## Unit Tests
- All unit tests must explicitly follow the **arrange-act-assert (AAA)** pattern
- Ensure coverage handles edge cases (such as null inputs, boundary limits) when generating tests
- Rust unit test function names should start with `test_`
- Group unit tests into dedicated submodules per target item within the same file (e.g., `mod foo_tests` and `mod bar_tests` for `struct Foo` and `struct Bar`, or `mod get_foo_tests` and `mod get_bar_tests` for `fn get_foo()` and `fn get_bar()`)
