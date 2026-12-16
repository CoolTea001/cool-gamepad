// Start the configuration window in development mode (`pnpm dev` from the
// repo root). Frontend edits are hot-reloaded by Vite; Rust edits under
// crates/gui trigger an incremental debug rebuild.
//
// Tauri CLI resolves the project (tauri.conf.json / Cargo.toml) from its
// working directory, so it has to run inside crates/gui, not crates/gui/web
// where the frontend package lives.
import { spawn, spawnSync } from 'node:child_process'
import { existsSync, mkdirSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const webDir = join(root, 'crates', 'gui', 'web')
const guiDir = join(root, 'crates', 'gui')
const debugDir = join(root, 'target', 'debug')

// A Low-integrity workspace makes cargo outputs inherit a Low mandatory label.
// A Low GUI cannot write the WebView2 profile under %LOCALAPPDATA%, so setup
// panics with 0x800700AA / 0x8000FFFF. build.ps1 raises the release binaries
// after every build; do the same for target\debug so the window and all later
// incremental rebuilds inherit Medium integrity.
function ensureDebugIntegrity() {
  if (process.platform !== 'win32') return

  mkdirSync(debugDir, { recursive: true })
  const dirResult = spawnSync(
    'icacls',
    [debugDir, '/setintegritylevel', '(OI)(CI)Medium'],
    { stdio: 'ignore', windowsHide: true },
  )
  if (dirResult.error || dirResult.status !== 0) {
    console.warn(
      'Could not raise target\\debug to Medium integrity. If the window panics with WebView2 error 0x800700AA, run pnpm dev from a normal (non-sandboxed) terminal.',
    )
    return
  }

  const exe = join(debugDir, 'cool-gamepad.exe')
  if (existsSync(exe)) {
    const exeResult = spawnSync('icacls', [exe, '/setintegritylevel', 'Medium'], {
      stdio: 'ignore',
      windowsHide: true,
    })
    if (exeResult.error || exeResult.status !== 0) {
      console.warn('Could not raise target\\debug\\cool-gamepad.exe to Medium integrity.')
    }
  }
}

// Also installs the Tauri CLI devDependency in crates/gui/web.
const install = spawnSync('pnpm --dir crates/gui/web install --frozen-lockfile', {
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
  console.error(`Tauri CLI not found at ${cli}. Run pnpm install in crates/gui/web.`)
  process.exit(1)
}

const daemonName = process.platform === 'win32' ? 'cool-gamepad-daemon.exe' : 'cool-gamepad-daemon'
const hasDaemon = ['debug', 'release'].some((profile) =>
  existsSync(join(root, 'target', profile, daemonName)),
)
if (!hasDaemon) {
  console.warn(
    'No cool-gamepad-daemon executable found; the window will show the offline screen until one is built (for example with .\\build.ps1).',
  )
}

ensureDebugIntegrity()

const child = spawn(process.execPath, [cli, 'dev'], { cwd: guiDir, stdio: 'inherit' })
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
