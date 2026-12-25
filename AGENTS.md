# Developing this Rust extension

Start with [dbdcx.yaml](dbdcx.yaml) and [src/lib.rs](src/lib.rs). [BUILD.bazel](BUILD.bazel)
uses `dbdcx_rust` to package all three functions into one WebAssembly component.
See the [README](README.md) for setup and publishing. Follow [DEVELOPMENT.md](DEVELOPMENT.md)
for test cases, tracing and LLDB.

## Changing a function

- Update the manifest, `dbdcx::export!`, SQL examples and tests together. Keep parameter order,
  types and nullability consistent. The build checks names and kinds. The tests exercise the actual calls.
- Use the Arrow crates re-exported by `dbdcx`. Another copy can give incompatible types.
  Return `dbdcx::Error` for invalid input. A panic traps the Wasm instance.
- In the batch callback passed to `ScalarWork::map`, return one value per input row in order, preserving NULLs.
- In `Function::describe_call` and the worker, use the same Arrow schema. Pass shared state as bytes
  with `constant_state`. Workers may run in different Wasm instances.
- Declare dependencies in `MODULE.bazel` and add them to both the Wasm and native Clippy targets
  in `BUILD.bazel`. Use Bazel for builds and tests.
- For a table input like `word_lengths`, declare `kind: table_input` in the manifest, describe the input
  and consume it by index. Validate each batch and keep reading until the input ends.
- Use host APIs for I/O. Bound large outputs by emitting batches and check for yields in long loops.

## Verifying changes

- Run `bazel test //:unit_test` when iterating on [the greeting](src/greeting.rs).
- Run `bazel run @dbdcx//bazel:rustfmt`, then `bazel test //:native_test`.
  Run one function with `bazel test //:hello_test`, `//:words_test` or `//:word_lengths_test`.
  Keep each native case independent. Use [tests/native.sh](tests/native.sh) to test composition.
- Add cases with `dbdcx_driver_case` in [BUILD.bazel](BUILD.bazel). Use a name without `_test` and add the
  generated test to `native_test`. For example, `words` gives you `:words_test`, `bazel run //:run_words`
  and `bazel run --config=debug //:debug_words`. Change [the fixture generator](tests/make_fixtures.py)
  and regenerate its Arrow streams when the inputs or expected results change.
- Add cases in [tests/browser.mjs](tests/browser.mjs) with `run` for constant arguments and `scalar` for scalars.
  Test table inputs with the native driver.
  Check actual values and cover empty input, NULLs or errors where relevant.
- Run `bazel test //...` before handing off changes. If WebKit is unavailable, use
  `bazel test -- //... -//:browser_test_webkit` and report the skipped browser.

## Updating the SDK

Keep the commit in `MODULE.bazel`, both workflow references and the driver link in `DEVELOPMENT.md` in sync.
Compare the root Rust toolchain block and `.bazelversion` with that SDK revision.
Let Bazel regenerate `MODULE.bazel.lock` and review the diff.
Use `.bazelrc.user` for a local checkout, for example `common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk`.
Keep machine-specific paths and build outputs out of Git.
