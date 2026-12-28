
## Phase 2 Completion Report
- **Done:**
  - Knight animation engine implemented in `<canvas>` using theme manifest.
  - Theme system: `theme.json` + PNG assets, hot switching, dynamic palette/fonts, `ThemeRegistry` discovery.
  - Settings UI updated with theme selector and improved layouts.
  - All Phase 2 invariants passed (tested in Windows VM).
- **Tested:**
  - Hot switching between "Knight" (bundled) and "Prueba" (external).
  - Palette changes (UI and knight sprites recolored dynamically).
  - Persistence across relaunch.
  - Font loading/switching verified.
- **Status:** Phase 2 complete. Ready for Phase 3 (AI integration).

## Phase 3 Implementation Notes (AI agents)

- Config gains `agents` settings (enabled, openCode, claudeCode, codex), all false by default.
- `src-tauri/src/agents.rs`: agent registry (opencode, claude-code, codex), raw event parsing, session state mapping, monitor thread that polls `%APPDATA%\Yelmo\agent-events` every 500 ms and emits `agents-updated`.
- Activating an agent writes: Claude Code -> `%USERPROFILE%\.claude\settings.json` (hooks block), Codex -> `%USERPROFILE%\.codex\hooks.json`, OpenCode -> plugin file in `%APPDATA%\opencode\plugins\yelmo-agents.js`; and a shared hook script `%APPDATA%\Yelmo\hooks\normalize.ps1` (Windows) / `normalize.sh` (Linux).
- Hook commands invoke the script with `-agent <id>`; the script reads the hook JSON from stdin and writes a raw event file per session.
- Frontend: Settings has the agents section; the notch open state shows `AgentIcon` (pixel glyph per worst session state).
- Tests: `tests/theme.test.ts` (locales, animation keys), Rust unit tests in `agents.rs` (event mapping, raw parse).
- Not tested in VM yet: activation of each agent, hook script execution, event ingestion, notch icon.
