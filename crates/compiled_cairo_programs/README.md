# Compiled Cairo programs

The Cairo0 programs in `programs/` are built in the starkware repo.

| Program | Used by |
| --- | --- |
| `leaf_simple_bootloader_compiled.json` | Leaf verifier circuits in the production and canonical small test registries |
| `aggregator_wrapper_compiled.json` | The applicative unpacking verifier |
| `privacy_simple_bootloader_compiled.json` | The privacy registries, prover, and verifier |
| `simple_output_compiled.json` | Tests that run a task with a prescribed output |
| `concat_aggregator_compiled.json` | The recursive tree's applicative fold test |

[The snapshot test](src/tests.rs) lists the source revision and Bazel target for
each program. Build the target in starkware, then strip its debug info before
copying the program here:

```sh
bazel build <target>
jq --indent 4 '.debug_info = null' "$(bazel info bazel-bin)/<artifact>.json" > <fixture>.json
```

After updating a program, run
`UPDATE_EXPECT=1 cargo test -p compiled_cairo_programs test_program_hash_snapshot`
to regenerate [the program hashes](src/program_hashes.rs).
