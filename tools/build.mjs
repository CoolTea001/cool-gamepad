// Release build for the desktop app (`pnpm build` from the repo root).
//
// Steps:
//   1. install the workspace and build the frontend — Tauri embeds
//      apps/desktop/web/dist into the executable at compile time
//   2. build the Rust app in release mode
//   3. on Windows, make sure the binary did not inherit a Low integrity label
//      (UIPI would silently drop SendInput towards normal-integrity apps)
//
// This replaces build.ps1 so the same command works on macOS and Linux, where
// the integrity check is a no-op.
import { spawnSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..')

function run(command, args, options = {}) {
  const result = spawnSync(command, args, {
    cwd: root,
    stdio: 'inherit',
    shell: process.platform === 'win32',
    ...options,
  })
  if (result.error) {
    console.error(`Could not run ${command}: ${result.error.message}`)
    process.exit(1)
  }
  if (result.status !== 0) process.exit(result.status ?? 1)
}

run('pnpm', ['install', '--frozen-lockfile'])
run('pnpm', ['--filter', '@cool-gamepad/web', 'build'])
// `custom-protocol` is what makes Tauri embed `web/dist` into the binary.
// Without it the app is treated as a dev client and tries to load `devUrl`,
// which shows a blank window outside `tauri dev`.
run('cargo', ['build', '--release', '-p', 'cool-gamepad', '--features', 'custom-protocol'])

// Sandboxed workspaces (and some corporate profiles) inherit a "Low" mandatory
// integrity label on new files. Windows UIPI drops SendInput from a Low process
// to normal Medium-integrity applications, which would make the mapper
// silently do nothing. Raise the exe to Medium only when it inherited Low.
if (process.platform === 'win32') {
  const exe = join(root, 'target', 'release', 'cool-gamepad.exe')
  if (existsSync(exe)) {
    const acl = spawnSync('icacls', [exe], { encoding: 'utf8', windowsHide: true })
    if ((acl.stdout ?? '').includes('Low Mandatory Level')) {
      spawnSync('icacls', [exe, '/setintegritylevel', 'Medium'], {
        stdio: 'inherit',
        windowsHide: true,
      })
      console.log('Raised cool-gamepad.exe: Low -> Medium (required for SendInput)')
    }
  }
}

const binary = join(root, 'target', 'release', process.platform === 'win32' ? 'cool-gamepad.exe' : 'cool-gamepad')
console.log(`\nBuilt: ${binary}`)
console.log('Run it once; it starts in the tray. Enable "autostart" in Settings if you want it at login.')
