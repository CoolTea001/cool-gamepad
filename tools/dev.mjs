// Start the app in development mode (`pnpm dev` from the repo root).
//
// Frontend edits are hot-reloaded by Vite; Rust edits under
// apps/desktop/src-tauri trigger an incremental debug rebuild. The Tauri CLI
// resolves the project from its working directory, so it has to run inside
// apps/desktop/src-tauri, not in apps/desktop/web where the frontend lives.
import { spawn, spawnSync } from 'node:child_process'
import { existsSync, mkdirSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const tauriDir = join(root, 'apps', 'desktop', 'src-tauri')
const webDir = join(root, 'apps', 'desktop', 'web')
const debugDir = join(root, 'target', 'debug')

// A Low-integrity workspace makes cargo outputs inherit a Low mandatory label.
// A Low app cannot write the WebView2 profile under %LOCALAPPDATA%, so window
// creation fails with 0x800700AA / 0x8000FFFF. build.mjs raises the release
// binaries after every build; do the same for target\debug so the window and
// all later incremental rebuilds inherit Medium integrity.
function ensureDebugIntegrity() {
  if (process.platform !== 'win32') return

  mkdirSync(debugDir, { recursive: true })
  const dirResult = spawnSync('icacls', [debugDir, '/setintegritylevel', '(OI)(CI)Medium'], {
    stdio: 'ignore',
    windowsHide: true,
  })
  if (dirResult.error || dirResult.status !== 0) {
    console.warn(
      'Could not raise target\\debug to Medium integrity. If the window fails with WebView2 error 0x800700AA, run pnpm dev from a normal (non-sandboxed) terminal.',
    )
    return
  }

  const exe = join(debugDir, 'cool-gamepad.exe')
  if (existsSync(exe)) {
    spawnSync('icacls', [exe, '/setintegritylevel', 'Medium'], {
      stdio: 'ignore',
      windowsHide: true,
    })
  }
}

// Installs the whole workspace from the repo root; the Tauri CLI is a
// devDependency of the web package, so one install covers it.
const install = spawnSync('pnpm install --frozen-lockfile', {
  cwd: root,
  stdio: 'inherit',
  shell: true,
})
if (install.error) {
  console.error(`Could not run pnpm: ${install.error.message}`)
  process.exit(1)
}
if (install.status !== 0) process.exit(install.status ?? 1)

const cli = join(webDir, 'node_modules', '@tauri-apps', 'cli', 'tauri.js')
if (!existsSync(cli)) {
  console.error(`Tauri CLI not found at ${cli}. Run pnpm install from the repo root.`)
  process.exit(1)
}

ensureDebugIntegrity()

const child = spawn(process.execPath, [cli, 'dev'], { cwd: tauriDir, stdio: 'inherit' })
child.on('error', (error) => {
  console.error(`Could not start the Tauri CLI: ${error.message}`)
  process.exit(1)
})
child.on('exit', (code) => {
  process.exit(code ?? 1)
})
for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) {
  process.on(signal, () => child.kill(signal))
}
