import { describe, expect, it } from 'provino'
import type { FolderCheck, ShellStatus } from './types'
import { type Owner, offersFix, routedAndStarts, verdictOf } from './verdict'

const HOME = '/Users/sam'
const SHIMS = `${HOME}/.envrouter/shims`
const zsh = (installed: boolean): ShellStatus => ({ shell: 'zsh', available: true, isDefault: true, installed, startupFiles: [`${HOME}/.zshrc`] })
const WORK: Owner = { profileId: 'p2', name: 'Work' }
const verdict = (check: FolderCheck, installed = true, toolRouted = true, owner: Owner | null = null) =>
  verdictOf(check, zsh(installed), 'claude', toolRouted, SHIMS, HOME, null, owner)

describe('verdictOf', () => {
  it('says EnvRouter is off, not that PATH is wrong, when the shell has no block', () => {
    // What the backend reports for an off shell with the tool installed: the tool itself is first on PATH.
    const v = verdict({ status: 'shadowedOnPath', path: `${HOME}/.local/bin/claude`, byPromptHook: false }, false)
    expect(v.headline).toBe('EnvRouter is off in zsh')
    expect(v.action).toEqual({ kind: 'enableShell' })
    expect(v.blocksShell).toBeUndefined()
    expect(v.values).toEqual([
      { label: 'runs', value: '~/.local/bin/claude' },
      { label: 'adds a block to', value: '~/.zshrc' },
    ])
  })

  it('blames PATH order only when the block is installed', () => {
    const v = verdict({ status: 'shadowedOnPath', path: `${HOME}/.local/bin/claude`, byPromptHook: false })
    expect(v.headline).toBe('Another claude comes first on PATH')
    expect(v.note).toBe("Keep EnvRouter's block at the end of ~/.zshrc.")
    expect(v.action).toEqual({ kind: 'openFile', path: `${HOME}/.zshrc` })
    expect(v.blocksShell).toBe(true)
  })

  it('blames a prompt hook, not the block, when one reordered PATH', () => {
    const v = verdict({ status: 'shadowedOnPath', path: `${HOME}/.local/share/mise/installs/node/22/bin/claude`, byPromptHook: true })
    expect(v.headline).toBe('Another claude comes first on PATH')
    expect(v.note).toBe("A prompt hook, such as mise or direnv, moves it ahead of EnvRouter's shims before every prompt.")
    expect(v.blocksShell).toBe(true)
  })

  it('names the missing profile setting before anything about the shell, and edits the folder owner or makes a profile', () => {
    const onPath: FolderCheck = { status: 'shadowedOnPath', path: `${HOME}/.local/bin/claude`, byPromptHook: false }
    const v = verdict(onPath, false, false)
    expect(v.headline).toBe('No profile sets claude yet')
    expect(v.action).toEqual({ kind: 'newProfile' })
    expect(offersFix(v)).toBe(true)
    expect(verdict(onPath, false, false, WORK).action).toEqual({ kind: 'editProfile', ...WORK })
  })

  it('offers to turn the shell on when nothing is on PATH and it is off', () => {
    expect(verdict({ status: 'notFound' }, false).action).toEqual({ kind: 'enableShell' })
  })

  it('asks to check again, with the vendor install command, when no profile sets a tool that is not installed', () => {
    const v = verdict({ status: 'notFound' }, true, false)
    expect(v.action).toEqual({ kind: 'recheck' })
    expect(v.values).toEqual([{ label: 'install', value: 'curl -fsSL https://claude.ai/install.sh | bash' }])
    expect(offersFix(v)).toBe(false)
  })

  it('offers to reinstall when a profile sets the tool but its shim link is missing', () => {
    const v = verdict({ status: 'notFound' })
    expect(v.note).toBe("EnvRouter's link for claude is missing, and claude itself isn't installed.")
    expect(v.values).toEqual([{ label: 'expected', value: '~/.envrouter/shims/claude' }])
    expect(v.action).toEqual({ kind: 'reinstall' })
  })

  it('does not offer to reinstall the shim when the tool itself is missing', () => {
    const v = verdict({ status: 'notInstalled' })
    expect(v.headline).toBe("claude isn't installed")
    expect(v.action).toEqual({ kind: 'recheck' })
    expect(v.values).toEqual([
      { label: 'shim', value: '~/.envrouter/shims/claude' },
      { label: 'install', value: 'curl -fsSL https://claude.ai/install.sh | bash' },
    ])
    expect(v.blocksShell).toBeUndefined()
    expect(verdict({ status: 'shimFailed', message: 'boom' }).action).toEqual({ kind: 'reinstall' })
  })

  it('reports a route with what it sets, the trigger that won and the real binary', () => {
    const routed: FolderCheck = {
      status: 'routed',
      profile: 'Work',
      profileId: 'p2',
      envVar: 'CLAUDE_CONFIG_DIR',
      value: `${HOME}/.claude-work`,
      mcp: [],
      mcpManagedBy: null,
      mcpSetBy: null,
      mcpClashes: [],
      loginOverrides: [],
      viaAlias: null,
      real: '/opt/bin/claude',
    }
    const v = verdictOf(routed, zsh(true), 'claude', true, SHIMS, HOME, `${HOME}/dev/work`)
    expect(v.tone).toBe('ok')
    expect(v.headline).toBe('Routed to Work')
    expect(v.values).toEqual([
      { label: 'sets', value: 'CLAUDE_CONFIG_DIR=~/.claude-work' },
      { label: 'via', value: '~/dev/work' },
      { label: 'runs', value: '/opt/bin/claude' },
    ])
  })

  it("says the account comes from a token variable when the profile sets the agent's folder", () => {
    const base: FolderCheck = {
      status: 'routed',
      profile: 'Work',
      profileId: 'p2',
      envVar: 'COPILOT_HOME',
      value: `${HOME}/.copilot-work`,
      mcp: [],
      mcpManagedBy: null,
      mcpSetBy: null,
      mcpClashes: [],
      loginOverrides: ['GH_TOKEN', 'GITHUB_TOKEN'],
      viaAlias: null,
      real: '/opt/bin/copilot',
    }
    const v = verdictOf(base, zsh(true), 'copilot', true, SHIMS, HOME, `${HOME}/dev/work`)
    expect(v.tone).toBe('warn')
    expect(v.headline).toBe('Routed to Work')
    // `sets` keeps its `via`; the account follows them.
    expect(v.values.map((x) => x.label)).toEqual(['sets', 'via', 'account', 'runs'])
    expect(v.values.find((x) => x.label === 'account')?.value).toBe('GH_TOKEN')
    // What to do comes first, so a short window's one-line note keeps it.
    expect(v.note).toMatch(/^Unset GH_TOKEN and GITHUB_TOKEN to use the login in ~\/\.copilot-work: /)
    expect(v.note).toContain('set GH_TOKEN, and copilot signs in with it')
    expect(v.action).toEqual({ kind: 'recheck' })
    expect(offersFix(v)).toBe(false)
    const mcpOnly = verdictOf({ ...base, envVar: null, value: null, mcp: ['github'] }, zsh(true), 'copilot', true, SHIMS, HOME)
    expect(mcpOnly.tone).toBe('ok')
    expect(mcpOnly.values.some((x) => x.label === 'account')).toBe(false)
  })

  it('counts MCP servers as routing, even when the profile leaves the config alone', () => {
    const base: FolderCheck = {
      status: 'routed',
      profile: 'Work',
      profileId: 'p2',
      envVar: null,
      value: null,
      mcp: [],
      mcpManagedBy: null,
      mcpSetBy: null,
      mcpClashes: [],
      loginOverrides: [],
      viaAlias: null,
      real: '/opt/bin/claude',
    }
    expect(verdict(base).tone).toBe('warn')
    const v = verdict({ ...base, mcp: ['github', 'linear'] })
    expect(v.tone).toBe('ok')
    expect(v.headline).toBe('Routed to Work')
    expect(v.values).toEqual([
      { label: 'mcp', value: 'github, linear' },
      { label: 'runs', value: '/opt/bin/claude' },
    ])
  })

  it("offers the agent's own file to open when it defines a server the profile hands it with the other transport", () => {
    const v = verdict({
      status: 'routed',
      profile: 'Work',
      profileId: 'p2',
      envVar: 'CLAUDE_CONFIG_DIR',
      value: `${HOME}/.claude-work`,
      mcp: ['github'],
      mcpManagedBy: null,
      mcpSetBy: null,
      mcpClashes: [
        { server: 'github', file: '/Volumes/dots/.codex/config.toml', openable: false },
        { server: 'linear', file: '/Volumes/dots/.codex/config.toml', openable: false },
        { server: 'github', file: `${HOME}/dev/work/.codex/config.toml`, openable: true },
      ],
      loginOverrides: [],
      viaAlias: null,
      real: '/opt/bin/claude',
    })
    expect(v.tone).toBe('problem')
    expect(v.headline).toBe("claude won't start here")
    expect(v.note).toBe(
      'Work and /Volumes/dots/.codex/config.toml (and 1 more file) both define github and linear, one as a command and the other as a URL, and claude merges servers that share a name. Rename one of them.',
    )
    // Open refuses a file outside the home folder, so the action is the first one inside it.
    expect(v.action).toEqual({ kind: 'openFile', path: `${HOME}/dev/work/.codex/config.toml` })
    expect(offersFix(v)).toBe(true)
  })

  it('offers no action when no clashing file is one Open can open', () => {
    const check: FolderCheck = {
      status: 'routed',
      profile: 'Work',
      profileId: 'p2',
      envVar: null,
      value: null,
      mcp: ['github'],
      mcpManagedBy: null,
      mcpSetBy: null,
      mcpClashes: [{ server: 'github', file: '/opt/repo/.codex/config.toml', openable: false }],
      loginOverrides: [],
      viaAlias: null,
      real: '/opt/bin/claude',
    }
    const v = verdict(check)
    expect(v.tone).toBe('problem')
    expect(v.note).toContain('/opt/repo/.codex/config.toml')
    expect(v.action).toBeUndefined()
    // A routed check the agent can't start in isn't a working route: no green slip, no first successful check.
    expect(routedAndStarts(check)).toBe(false)
    expect(routedAndStarts({ ...check, mcpClashes: [] })).toBe(true)
  })

  it('names an alias the run goes through on its way to the shim', () => {
    const v = verdict({
      status: 'routed',
      profile: 'Work',
      profileId: 'p2',
      envVar: 'CLAUDE_CONFIG_DIR',
      value: `${HOME}/.claude-work`,
      mcp: [],
      mcpManagedBy: null,
      mcpSetBy: null,
      mcpClashes: [],
      loginOverrides: [],
      viaAlias: 'claude --model opus',
      real: '/opt/bin/claude',
    })
    expect(v.tone).toBe('ok')
    expect(v.headline).toBe('Routed to Work')
    expect(v.values).toContainEqual({ label: 'alias', value: 'claude --model opus' })
  })

  it("says the profile's MCP servers are off on a machine whose admin manages them", () => {
    const managed = '/Library/Application Support/ClaudeCode/managed-mcp.json'
    const base: FolderCheck = {
      status: 'routed',
      profile: 'Work',
      profileId: 'p2',
      envVar: null,
      value: null,
      mcp: [],
      mcpManagedBy: managed,
      mcpSetBy: null,
      mcpClashes: [],
      loginOverrides: [],
      viaAlias: null,
      real: '/opt/bin/claude',
    }
    const loose = verdict(base)
    expect(loose.tone).toBe('warn')
    expect(loose.note).toBe(`Work doesn't set claude, and its MCP servers are off because ${managed} manages them on this machine.`)
    const routed = verdict({ ...base, envVar: 'CLAUDE_CONFIG_DIR', value: `${HOME}/.claude-work` })
    expect(routed.tone).toBe('ok')
    expect(routed.headline).toBe('Routed to Work')
    expect(routed.note).toBe(`Work sets claude's config, but its MCP servers are off because ${managed} manages them on this machine.`)
  })

  it("says the profile's MCP servers are off when the terminal sets the variable that would carry them", () => {
    const v = verdictOf(
      {
        status: 'routed',
        profile: 'Work',
        profileId: 'p2',
        envVar: 'QWEN_HOME',
        value: `${HOME}/.qwen-work`,
        mcp: [],
        mcpManagedBy: null,
        mcpSetBy: 'QWEN_CODE_SYSTEM_DEFAULTS_PATH',
        mcpClashes: [],
        loginOverrides: [],
        viaAlias: null,
        real: '/opt/bin/qwen',
      },
      zsh(true),
      'qwen',
      true,
      SHIMS,
      HOME,
    )
    expect(v.tone).toBe('ok')
    expect(v.note).toBe("Work sets qwen's config, but its MCP servers are off because this terminal sets QWEN_CODE_SYSTEM_DEFAULTS_PATH.")
  })

  it('says a profile owns the folder but leaves the agent alone, when it sets neither config nor servers', () => {
    const v = verdict({
      status: 'routed',
      profile: 'Work',
      profileId: 'p2',
      envVar: null,
      value: null,
      mcp: [],
      mcpManagedBy: null,
      mcpSetBy: null,
      mcpClashes: [],
      loginOverrides: [],
      viaAlias: null,
      real: '/opt/bin/claude',
    })
    expect(v.tone).toBe('warn')
    expect(v.headline).toBe('Owned by Work')
    expect(v.note).toBe("Work doesn't set claude, so it uses its default config here.")
  })

  it('edits the owner when it is the one the verdict names, and checks again when the config has moved on', () => {
    const owned: FolderCheck = {
      status: 'routed',
      profile: 'Work',
      profileId: 'p2',
      envVar: null,
      value: null,
      mcp: [],
      mcpManagedBy: null,
      mcpSetBy: null,
      mcpClashes: [],
      loginOverrides: [],
      viaAlias: null,
      real: '/opt/bin/claude',
    }
    expect(verdict(owned, true, true, WORK).action).toEqual({ kind: 'editProfile', ...WORK })
    expect(verdict(owned, true, true, { profileId: 'p3', name: 'Home' }).action).toEqual({ kind: 'recheck' })
    // Names repeat; a different profile called Work isn't this one.
    expect(verdict(owned, true, true, { profileId: 'p9', name: 'Work' }).action).toEqual({ kind: 'recheck' })
    expect(verdict(owned).action).toEqual({ kind: 'recheck' })
    expect(offersFix(verdict(owned, true, true, WORK))).toBe(false)
  })

  it('says no profile owns a folder, and names no trigger for it', () => {
    const unowned: FolderCheck = {
      status: 'routed',
      profile: null,
      profileId: null,
      envVar: null,
      value: null,
      mcp: [],
      mcpManagedBy: null,
      mcpSetBy: null,
      mcpClashes: [],
      loginOverrides: [],
      viaAlias: null,
      real: '/opt/bin/claude',
    }
    const v = verdictOf(unowned, zsh(true), 'claude', true, SHIMS, HOME, `${HOME}/dev`)
    expect(v.tone).toBe('neutral')
    expect(v.headline).toBe('No profile owns this folder')
    expect(v.note).toBe('claude uses its default config here.')
    expect(v.values).toEqual([{ label: 'runs', value: '/opt/bin/claude' }])
    expect(v.action).toEqual({ kind: 'newProfile' })
    expect(offersFix(v)).toBe(false)
  })

  it('names a shell function that runs before the shim, and opens the file that defines it', () => {
    const origin = `${HOME}/.config/zsh/functions.zsh`
    const v = verdict({ status: 'shadowedByShell', kind: 'function', origin })
    expect(v.headline).toBe('A zsh function named claude runs first')
    expect(v.values).toEqual([{ label: 'defined in', value: '~/.config/zsh/functions.zsh' }])
    expect(v.action).toEqual({ kind: 'openFile', path: origin })
    expect(v.blocksShell).toBe(true)
  })

  it("sends an alias, which has no file to name, to the shell's startup file to look in", () => {
    const v = verdict({ status: 'shadowedByShell', kind: 'alias', origin: null })
    expect(v.headline).toBe('A zsh alias named claude runs first')
    expect(v.values).toEqual([{ label: 'look in', value: '~/.zshrc' }])
    expect(v.action).toEqual({ kind: 'openFile', path: `${HOME}/.zshrc` })
  })
})
