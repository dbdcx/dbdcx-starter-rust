# Developing this Rust extension

Start with [dbdcx.yaml](dbdcx.yaml) and [src/lib.rs](src/lib.rs). [BUILD.bazel](BUILD.bazel)
uses `dbdcx_rust` to package both functions into one WebAssembly component.
Use the [README](README.md) for setup and publishing.

## Changing a function

- Update the manifest, `dbdcx::export!`, SQL examples and tests together. Keep parameter order,
  types and nullability consistent. The build checks names and kinds. The tests exercise the actual calls.
- Use the Arrow crates re-exported by `dbdcx`. Another copy can give incompatible types.
  Return `dbdcx::Error` for invalid input. A panic traps the Wasm instance.
- In `ScalarFunction::evaluate`, return one value per input row in order, preserving NULLs.
- In `Function::describe_call` and the worker, use the same Arrow schema. Pass task state as bytes
  with `constant_state`. Workers may run in different Wasm instances.
- Declare dependencies in `MODULE.bazel` and add them to both the Wasm and native Clippy targets
  in `BUILD.bazel`. Use Bazel for builds and tests.
- Use host APIs for I/O. Bound large outputs by emitting batches and check for yields in long loops.

## Verifying changes

- Run `bazel test //:unit_test` when iterating on [the greeting](src/greeting.rs).
- Run `bazel run @dbdcx//bazel:rustfmt`, then `bazel test //:native_test`.
  [tests/native.sh](tests/native.sh) uses the SDK driver to call the packaged component.
- Add cases in [tests/browser.mjs](tests/browser.mjs) with `run` for tables and `scalar` for scalars.
  Check actual values and cover empty input, NULLs or errors where relevant.
- Run `bazel test //...` before handing off changes. If WebKit is unavailable, use
  `bazel test -- //... -//:browser_test_webkit` and report the skipped browser.

## Updating the SDK

If you configure publishing, keep the commit in `MODULE.bazel` and both workflow references identical.
Compare the root Rust toolchain block and `.bazelversion` with that SDK revision.
Let Bazel regenerate `MODULE.bazel.lock` and review the diff.
Use `.bazelrc.user` for a local checkout, for example `common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk`.
Keep machine-specific paths and build outputs out of Git.
