## Summary

<!-- What changed and why? Keep it user-visible. -->

## Related issue

<!-- Fixes #123, refs #456, or "none". -->

## Verification

- [ ] `npm run format:check`
- [ ] `npm run typecheck`
- [ ] `npm run lint`
- [ ] `npm test`
- [ ] `npm run test:coverage`
- [ ] `npm run check:locales`
- [ ] `npm run check:version`
- [ ] `npm run check:contracts`
- [ ] `npm run build && npm run check:bundle`
- [ ] `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`
- [ ] `cargo clippy --manifest-path src-tauri/Cargo.toml --workspace --all-targets -- -D warnings`
- [ ] `cargo test --manifest-path src-tauri/Cargo.toml --workspace`
- [ ] `npm run test:e2e` (after `npx playwright install chromium`)

## UI changes

<!-- Screenshots for light and dark schemes, plus the minimum window size (980x680) when layout changed. -->

## Checklist

- [ ] The change is focused and does not include unrelated formatting churn.
- [ ] Comments follow the rustdoc/JSDoc convention and describe current behavior only.
- [ ] New behavior has a regression test where practical.
- [ ] New or changed strings exist in both the Russian and the English dictionaries.
- [ ] DTO changes are applied to `catalog/src/**/model.rs` and `src/api/contracts.ts` together.
- [ ] No secrets or personal paths are committed.
- [ ] No generated files (`dist`, `node_modules`, `src-tauri/target`, `coverage`) are committed.
