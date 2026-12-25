# Upstream baseline checked for this overlay

**Checked:** 2026-12-26  
**Fork:** `https://github.com/kadirnacar/vscode`  
**Branch displayed by GitHub:** `main`  
**Repository relationship:** public fork of `microsoft/vscode`

| Item | Value observed on the public fork |
|---|---|
| Git baseline commit | `bec937b615796a34883bad40427d3127aabb484d` (`main`) |
| `.nvmrc` | `24.23.0` |
| `package.json#packageManager` | `pnpm@12.26.0` |
| Repository package scripts | `gulp` script invokes `node --experimental-strip-types --max-old-space-size=8192 ./node_modules/gulp/bin/gulp.js` |
| Web/REH Gulp target in current Microsoft build notes | `vscode-reh-web-darwin-arm64-min` |
| Local Gulp package directory (from `build/gulpfile.reh.ts`) | `../vscode-reh-web-darwin-arm64` (relative to checkout) |
| Azure pipeline post-package rename | `../vscode-server-darwin-arm64-web` |
| Server launcher | `bin/code-server-oss` |
| Actual port discovery line in current server source | `Extension host agent listening on <port>` |
| Dynamic port support | `--port 0` chooses a random free port |
| Private token-file argument | `--connection-token-file <path>` |
| Server/user/extension state arguments | `--server-data-dir`, `--user-data-dir`, `--extensions-dir` |

## Primary sources

- Fork repository: <https://github.com/kadirnacar/vscode>
- Fork `.nvmrc`: <https://github.com/kadirnacar/vscode/blob/main/.nvmrc>
- Fork `package.json`: <https://github.com/kadirnacar/vscode/blob/main/package.json>
- Microsoft build instructions (`buildNext.instructions.md`): <https://github.com/microsoft/vscode/blob/main/.github/instructions/buildNext.instructions.md>
- Microsoft `src/server-main.ts`: <https://github.com/microsoft/vscode/blob/main/src/server-main.ts>
- Microsoft `src/vs/server/node/serverEnvironmentService.ts`: <https://github.com/microsoft/vscode/blob/main/src/vs/server/node/serverEnvironmentService.ts>
- Tauri v2 sidecar docs: <https://v2.tauri.app/develop/sidecar/>

## Snapshot caveat

The clean-start branch was created from the verified `main` HEAD `bec937b615796a34883bad40427d3127aabb484d`. The operator should confirm the local checkout with `git rev-parse HEAD` after pulling the integration branch.
