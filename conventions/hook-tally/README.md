# hook-tally — Token-2022 Transfer Hook

A small Anchor program implementing the [Token-2022 Transfer Hook Interface](https://solana.com/developers/guides/token-extensions/transfer-hook). When a token of a hooked mint is transferred, the hook fires and increments a per-mint counter PDA.

## What this exercises

- Token-2022 mint creation with the TransferHook extension
- `ExtraAccountMetaList` PDA: how a hook program declares extra accounts Token-2022 should resolve at transfer time
- `TransferHookAccount` extension on token accounts — the `transferring` bit Token-2022 sets during a real transfer, used for the canonical "called from inside a transfer" security check
- Anchor v1's `#[instruction(discriminator = ...)]` attribute (replaces the old `#[interface]` macro)
- Manual PDA allocation via System Program CPI with signer seeds (when account size is dynamic)
- LiteSVM integration tests — full transfer-hook lifecycle, all in-process, ~50ms

## Layout

```
programs/hook-tally/src/lib.rs   The program: two instructions + Counter state
tests/integration.rs              LiteSVM tests covering load → mint → init → transfer
Anchor.toml, Cargo.toml           Workspace config
```

## Run

```bash
cargo test --test integration     # all tests, in-process
anchor build                       # SBF binary + IDL
```

## Key references

- [Solana Docs — Transfer Hook guide](https://solana.com/developers/guides/token-extensions/transfer-hook)
- [program-examples / transfer-hook (Anchor)](https://github.com/solana-developers/program-examples/tree/main/tokens/token-2022/transfer-hook)
- [Chainstack — Anchor 0.31 Transfer Hooks guide](https://chainstack.com/solana-transfer-hooks-anchor-token-2022/)

## Three security checks every hook needs

When mutating PDA state in a transfer hook, validate:

1. **The mint calling your hook is one you actually support** — otherwise any mint can invoke your program and touch your PDAs.
2. **The token accounts are in transferring state** — the `TransferHookAccount.transferring` bit. Without this, attackers call your hook outside a real transfer.
3. **The token accounts actually belong to the mint passed in** — an attacker can create their own hook that calls yours, passing fake accounts with a legitimate mint.

`check_is_transferring` in `lib.rs` implements (2). Adding (1) and (3) would harden the program further before any production use.
