# IVA View design

Before planning, changing or reviewing UI, interactions, icons or branding in this repository, read [DESIGN.md](DESIGN.md) and the shared IVA design specification in each session.

1. Resolve the shared design directory from `IVA_DESIGN_DIR` if set, otherwise try `../IVA/Design` relative to the repository root. Read both `DESIGN.md` and `tokens.json` there. Distinguish approved choices from proposed values.
2. If the shared files are unavailable, use the local design reference and existing UI conventions. Mention this limitation in the handoff. Keep private documents, internal repository URLs and machine-specific paths out of the public tree. Builds must remain self-contained.
3. Preserve image position and zoom when panels open. Keep data colors independent of the UI theme. Check affected layouts in light and dark themes and at multiple display scales. Report untested environments.
4. For icon changes, follow the synchronization instructions in the local design reference and verify the resulting assets.
