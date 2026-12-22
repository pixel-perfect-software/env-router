// `tauri build` refuses an npm package whose major.minor differs from its crate's. CI never runs it,
// so without this a mismatch would first fail a tagged release. `pnpm update-deps` moves the npm
// half and `cargo update -p <crate>` the other.

// @ts-expect-error: no @types/node here; the test runs in node.
import { readFileSync } from 'node:fs'
import { expect, it } from 'provino'
import manifest from '../../package.json'

const read = (path: string): string => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8')
const minor = (version: string | undefined) => version?.split('.').slice(0, 2).join('.')

it("keeps each Tauri npm package on its crate's major.minor", () => {
  const lock = read('Cargo.lock')
  const crateVersion = (name: string) => lock.match(new RegExp(`^name = "${name}"\\nversion = "(.+)"$`, 'm'))?.[1]

  const packages = Object.keys(manifest.dependencies).filter((name) => name.startsWith('@tauri-apps/'))
  expect(packages).toContain('@tauri-apps/api')
  for (const name of packages) {
    const crate = name === '@tauri-apps/api' ? 'tauri' : name.replace('@tauri-apps/', 'tauri-')
    const installed: string = JSON.parse(read(`node_modules/${name}/package.json`)).version
    expect(`${name} ${minor(installed)}`).toBe(`${name} ${minor(crateVersion(crate))}`)
  }
})
