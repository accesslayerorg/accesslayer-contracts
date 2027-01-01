# Reentrancy protection

Use `common::guard::ReentrancyGuard` at the start of every entrypoint that
changes balances, claims or distributes value, or calls another contract while
state is being updated. Keep the guard alive for the entire operation:

```rust
let _guard = ReentrancyGuard::enter(&env);
```

The guard stores its lock in temporary contract storage and rejects nested
entry with `common::guard::Error::Reentrant`. Its scope guard clears the lock
when the operation returns, including `Result::Err`; a contract trap reverts
the whole invocation and its storage changes. Do not call `exit` early or
perform an external call before entering the guard.

Guard shared internal implementations where possible, so public aliases share
one protected path. Protect external token transfers in both their funding and
claiming paths. Add a reentrant mock-contract test whenever a new external
call or value-moving entrypoint is introduced, and check that failed callbacks
leave balances and accounting unchanged.

# Authorization matrix

Every public entrypoint on `CreatorKeysContract` is tracked in
[`creator-keys/tests/auth_matrix.rs`](../creator-keys/tests/auth_matrix.rs) so a
missing `require_auth` call cannot silently expose state-changing functions.

- State-changing entrypoints are listed in `AUTH_MATRIX` with their expected
  role (`Role::Admin`, `Role::Creator`, `Role::Holder`, `Role::Governor`, or
  `Role::Anyone("reason")` for intentionally permissionless cranks/hooks).
- Read-only view functions are listed in `READ_ONLY_ENTRYPOINTS`.
- `creator-keys/build.rs` and `scripts/check-auth-matrix.py` (run in CI on every
  pull request) fail the build if any `pub fn` in
  `#[contractimpl] impl CreatorKeysContract` is missing from the matrix.

## Adding a new entrypoint to the matrix

1. **Enforce authorization in contract code.** Call `<signer>.require_auth()` at
   the start of every protected state-changing entrypoint and verify the caller
   matches the expected role (for example `assert_is_admin(&env, &admin)?`).
2. **Register the entrypoint in `creator-keys/tests/auth_matrix.rs`.**
   - For state-changing functions, add a `MatrixEntry` to `AUTH_MATRIX` in
     alphabetical order:
     ```rust
     MatrixEntry { name: "my_new_entrypoint", role: Role::Admin },
     ```
   - For intentionally permissionless functions, use `Role::Anyone(...)` with a
     concise reason explaining why no signer is required:
     ```rust
     MatrixEntry {
         name: "my_permissionless_crank",
         role: Role::Anyone("Permissionless execution after timelock expiry."),
     },
     ```
   - For pure read-only views, add the function name to `READ_ONLY_ENTRYPOINTS`.
3. **Add a table-driven test case.** Use `verify_protected_entrypoint` (and
   `verify_wrong_role_caller_reverts` for role-gated functions) or
   `verify_permissionless_entrypoint` in the matching role test so the test suite
   asserts that missing auth (`env.set_auths(&[])`) and wrong signers revert,
   while the expected signer succeeds with exact `env.auths()` arguments.
4. **Verify locally before opening a PR:**
   ```bash
   python3 scripts/check-auth-matrix.py
   cargo test -p creator-keys --test auth_matrix
   ```
