// Under an agent's folder in the profile inspector: what that folder holds, read only. One disclosure line, closed by default, whose
// summary counts the folder's own items and says what's wrong without being opened. A row opens its file in the user's editor.

import { type ReactNode, useEffect, useId, useRef, useState } from 'react'
import { errorMessage, openInEditor } from '../lib/api'
import { tildify } from '../lib/paths'
import { listOf, plural } from '../lib/text'
import type { AgentFolder, ConfigFolderItem, ConfigKindListing, InstructionFile, InstructionImport, KindFolder, Unread } from '../lib/types'
import { Button, DISCLOSED, DisclosureButton, StatusTile, ValueText } from './ui'

/** How many items a list shows before "Show All". */
const FIRST = 8

/** Each kind's heading, its count in the summary, and what one is called where a row is named. */
const KINDS: Record<ConfigKindListing['kind'], { title: string; one: string; many: string }> = {
  rules: { title: 'Rules', one: 'rule', many: 'rules' },
  skills: { title: 'Skills', one: 'skill', many: 'skills' },
  commands: { title: 'Commands', one: 'command', many: 'commands' },
  agents: { title: 'Agents', one: 'agent', many: 'agents' },
  outputStyles: { title: 'Output styles', one: 'output style', many: 'output styles' },
}

interface Agent {
  label: string
  envVar: string
}

export function ConfigContents({
  agent,
  folder,
  home,
  reading,
}: {
  agent: Agent
  /** The last answer for this agent; none before the first. */
  folder: AgentFolder | undefined
  home: string
  /** The answer is taking long enough to say so. */
  reading: boolean
}) {
  const failed = folder?.status === 'failed'
  // The agent's own default folder that was never made is nothing to say, though a folder it shares with other profiles may still hold some.
  const quiet =
    folder?.status === 'absent' &&
    folder.isDefault &&
    folder.unread.length === 0 &&
    folder.kinds.every((kind) => kind.folders.every((f) => f.items.length === 0 && f.unread.length === 0 && !f.partial))
  return (
    <>
      {/* Mounted and never hidden, so what it comes to say is announced without moving focus. */}
      <div role="status" className="text-caption text-ink-2 [&:not(:empty)]:mt-1">
        {/* As tall as the line that takes its place, so an answer moves nothing below it. */}
        {!folder && reading && <p className="flex min-h-[26px] items-center italic">Reading…</p>}
        {failed && (
          <p className="flex gap-1.5 select-text">
            <span className="mt-px flex">
              <Warn />
            </span>
            <span className="min-w-0 break-words">
              <ValueText text={folder.problem ?? ''} home={home} />
            </span>
          </p>
        )}
        {folder && !failed && !quiet && nothingIn(folder, home)}
      </div>
      {folder && !failed && !quiet && <Listing agent={agent} folder={folder} home={home} />}
    </>
  )
}

/** Whether the folder itself holds anything: folders shared with other profiles, or named by a setting, aren't "here". */
const holdsInstructions = (folder: AgentFolder) => folder.instructions.some((file) => file.state !== 'missing')

/** The sentence for a folder that isn't there or holds nothing of the user's; none when there's something to list. */
function nothingIn(folder: AgentFolder, home: string): string | null {
  if (folder.status === 'absent') return folder.isDefault ? null : "This folder doesn't exist yet."
  const own = folder.kinds.flatMap((kind) => kind.folders).filter((f) => f.scope === 'own')
  const held = holdsInstructions(folder) || folder.unread.length > 0 || own.some((f) => f.items.length > 0 || f.unread.length > 0 || f.partial)
  if (held) return null
  return folder.isDefault ? `Nothing of yours in ${tildify(folder.folder, home)} yet.` : 'Nothing of yours here yet.'
}

function Listing({ agent, folder, home }: { agent: Agent; folder: AgentFolder; home: string }) {
  const [open, setOpen] = useState(false)
  // Why a file didn't open, under the list it was asked from.
  const [openError, setOpenError] = useState<string | null>(null)
  const errorLine = useRef<HTMLParagraphElement>(null)
  useEffect(() => {
    if (openError) errorLine.current?.scrollIntoView({ block: 'nearest' })
  }, [openError])
  const id = useId()

  const openFile = async (path: string) => {
    setOpenError(null)
    try {
      await openInEditor(path)
    } catch (err) {
      setOpenError(errorMessage(err))
    }
  }

  const folders = folder.kinds.flatMap((kind) => kind.folders.map((f) => ({ kind: kind.kind, ...f })))
  const items = folders.flatMap((f) => f.items)
  const imports = folder.instructions.flatMap((file) => file.imports)
  const skipped = items.filter((item) => item.skipped).length
  const unreadable =
    folder.unread.length +
    folders.reduce((n, f) => n + f.unread.length, 0) +
    [...items, ...imports, ...folder.instructions].filter((entry) => entry.problem).length

  const counts = folders
    .filter((f) => f.scope === 'own' && f.items.length > 0)
    .map((f) => plural(f.items.length, KINDS[f.kind].one, KINDS[f.kind].many))
  const own = [...(holdsInstructions(folder) ? ['Instructions'] : []), ...counts]
  const elsewhere = folders.filter((f) => f.scope !== 'own').flatMap((f) => f.items.map(() => f))
  const trouble = [skipped ? `${skipped} skipped` : '', unreadable ? `${unreadable} couldn't be read` : ''].filter(Boolean)
  const partial = folders.some((f) => f.partial)

  const where = folder.isDefault ? tildify(folder.folder, home) : null

  // With nothing of its own, only what comes from elsewhere is left to open.
  let summary = own.join(', ')
  if (summary && where) summary += ` in ${where}`
  if (!summary && elsewhere.length > 0) {
    const kind = new Set(elsewhere.map((f) => f.kind)).size === 1 ? KINDS[elsewhere[0].kind] : null
    const from = elsewhere.every((f) => f.scope === 'shared') ? 'shared by every profile' : 'from other folders'
    summary = `${plural(elsewhere.length, kind?.one ?? 'item', kind?.many ?? 'items')} ${from}`
  }
  if (!summary && partial && trouble.length === 0) summary = 'More than EnvRouter lists'
  const expandable = summary !== '' || trouble.length > 0

  return (
    <div className="mt-1">
      {expandable && (
        <DisclosureButton open={open} controls={id} onToggle={() => setOpen((o) => !o)}>
          <span className="min-w-0">
            <span className="sr-only">{agent.label}:</span> {summary}
            {trouble.length > 0 && (
              <>
                {/* The badge is what sets it off, in the line or at the start of a wrapped one; read out, a comma does. */}
                {summary && <span className="sr-only">,</span>}{' '}
                <span className="whitespace-nowrap">
                  <span className="inline-flex">
                    <Warn />
                  </span>{' '}
                  {trouble[0]}
                </span>
                {trouble.length > 1 && `, ${trouble[1]}`}
              </>
            )}
          </span>
        </DisclosureButton>
      )}
      {expandable && open && (
        <div id={id} className={`${DISCLOSED} space-y-2`}>
          {folder.unread.map((entry) => (
            <CouldNotRead key={entry.path + entry.reason} entry={entry} home={home} />
          ))}
          <Instructions files={folder.instructions} home={home} onOpen={openFile} />
          {folders
            .filter((f) => f.items.length > 0 || f.unread.length > 0 || f.partial)
            .map((f) => (
              <Folder key={`${f.kind} ${f.scope} ${f.path}`} folder={f} kind={f.kind} agent={agent} home={home} onOpen={openFile} />
            ))}
        </div>
      )}
      <p ref={errorLine} role="alert" className="mt-1 text-caption text-problem select-text empty:hidden">
        {openError && <ValueText text={openError} home={home} />}
      </p>
    </div>
  )
}

/** The instructions files and what each imports. A file that isn't there is only worth saying when none is. */
function Instructions({ files, home, onOpen }: { files: InstructionFile[]; home: string; onOpen: (path: string) => void }) {
  const id = useId()
  const there = files.filter((file) => file.state !== 'missing')
  const shown = there.length > 0 ? there : files
  const read = files.find((file) => file.state === 'loaded')
  if (shown.length === 0) return null
  return (
    <div>
      <Label id={id}>Instructions</Label>
      <ul aria-labelledby={id}>
        {shown.map((file) => (
          <li key={file.path}>
            <Row
              name={file.name}
              open={`Open ${file.name}, an instructions file, in your editor`}
              opens={file.opens}
              onOpen={onOpen}
              facts={[
                file.target && { text: <>Linked from {tildify(file.target, home)}</>, title: file.target },
                file.state === 'missing' && { text: 'Not there' },
                file.state === 'empty' && { text: 'Empty' },
                file.state === 'shadowed' && { text: `Not read: ${read?.name} comes first` },
                file.problem !== null && { text: file.problem, warn: true },
              ]}
            />
            <Imports imports={file.imports} by={file.name} home={home} onOpen={onOpen} />
            {file.partial && <Partial />}
          </li>
        ))}
      </ul>
    </div>
  )
}

/** What a file imports, each with what that imports in turn: the answer is one list in reading order, with how deep each one is. */
function Imports({ imports, by, home, onOpen }: { imports: InstructionImport[]; by: string; home: string; onOpen: (path: string) => void }) {
  if (imports.length === 0) return null
  const starts = imports.flatMap((entry, i) => (entry.hop === imports[0].hop ? [i] : []))
  return (
    <ul aria-label={`Imported by ${by}`} className="pl-3">
      {starts.map((start, i) => {
        const entry = imports[start]
        const path = tildify(entry.path, home)
        return (
          <li key={entry.path}>
            <Row
              name={path}
              lead="also reads"
              open={`Open ${path}, an imported file, in your editor`}
              opens={entry.opens}
              onOpen={onOpen}
              facts={[entry.state === 'missing' && { text: 'Not there' }, entry.problem !== null && { text: entry.problem, warn: true }]}
            />
            <Imports imports={imports.slice(start + 1, starts[i + 1])} by={path} home={home} onOpen={onOpen} />
          </li>
        )
      })}
    </ul>
  )
}

/** One folder's items of a kind. */
function Folder({
  folder,
  kind,
  agent,
  home,
  onOpen,
}: {
  folder: KindFolder
  kind: ConfigKindListing['kind']
  agent: Agent
  home: string
  onOpen: (path: string) => void
}) {
  const [all, setAll] = useState(false)
  const list = useRef<HTMLUListElement>(null)
  const id = useId()
  // "Show All" goes away when pressed, so focus moves to the first item it revealed rather than falling to the page.
  useEffect(() => {
    if (!all) return
    const row = list.current?.children[FIRST]
    const target = row?.querySelector<HTMLElement>('button') ?? (row as HTMLElement | undefined)
    target?.focus()
  }, [all])

  const { title, one, many } = KINDS[kind]
  const path = tildify(folder.path, home)
  const from = {
    own: null,
    shared: `read by every ${agent.label} profile`,
    defaultOnly: `read while ${agent.envVar} is unset`,
    setting: `from ${folder.setting}`,
  }[folder.scope]

  return (
    <div>
      <Label id={id}>{from ? `${title} in ${path}, ${from}` : title}</Label>
      {folder.target && (
        <p className="px-1 text-caption text-ink-2" title={folder.target}>
          Linked from {tildify(folder.target, home)}
        </p>
      )}
      <ul ref={list} aria-labelledby={id}>
        {(all ? folder.items : folder.items.slice(0, FIRST)).map((item) => {
          const name = kind === 'commands' ? `/${item.name}` : item.name
          return (
            <li key={item.path} tabIndex={-1} className="rounded-control">
              <Row
                name={name}
                description={item.description}
                open={`Open ${name}, ${/^[aeiou]/.test(one) ? 'an' : 'a'} ${one}, in your editor`}
                opens={item.opens}
                onOpen={onOpen}
                facts={itemFacts(item, one, agent, home)}
              />
            </li>
          )
        })}
      </ul>
      {!all && folder.items.length > FIRST && (
        <Button
          kind="plain"
          className="!mx-0 !h-6 !px-1 text-small"
          aria-label={`Show All ${folder.items.length} ${many} for ${agent.label}`}
          onClick={() => setAll(true)}
        >
          Show All {folder.items.length}
        </Button>
      )}
      {folder.unread.map((entry) => (
        <CouldNotRead key={entry.path + entry.reason} entry={entry} home={home} />
      ))}
      {folder.partial && <Partial />}
    </div>
  )
}

interface Fact {
  text: ReactNode
  title?: string
  warn?: boolean
}

function itemFacts(item: ConfigFolderItem, kind: string, agent: Agent, home: string): (Fact | false | null | '')[] {
  const missing = item.missing.join(' or ')
  return [
    item.target && { text: <>Linked from {tildify(item.target, home)}</>, title: item.target },
    item.from && { text: `From ${item.from}` },
    item.skipped === 'fields' && { text: `No ${missing}, so ${agent.label} skips it`, warn: true },
    item.skipped === 'link' && { text: `${agent.label} skips a linked ${kind}`, warn: true },
    item.skipped === null && item.missing.length > 0 && { text: `Needs a ${listOf(item.missing)}` },
    item.problem !== null && { text: item.problem, warn: true },
  ]
}

/**
 * A name and its description on one line, what's to know about it under them. The whole row is a button that opens the file; where
 * there's nothing to open it's plain text. `lead` is a word ahead of the name.
 */
function Row({
  name,
  lead,
  description,
  open,
  opens,
  onOpen,
  facts,
}: {
  name: string
  lead?: string
  description?: string | null
  /** The button's name, which says what it does. */
  open: string
  opens: string | null
  onOpen: (path: string) => void
  facts: (Fact | false | null | '')[]
}) {
  const id = useId()
  const notes = facts.filter((fact): fact is Fact => Boolean(fact))
  const content = (
    <>
      <span className="flex min-w-0 items-baseline gap-2">
        {lead && <span className="shrink-0 text-caption text-ink-2">{lead}</span>}
        {/* Beside a description a name keeps its space; alone it wraps, so a path's own file name is never the part cut off. */}
        <span
          className={`font-mono text-caption text-ink ${description ? 'max-w-[60%] shrink-0 truncate' : 'min-w-0 break-all'}`}
          title={description ? name : undefined}
        >
          {name}
        </span>
        {description && (
          <span id={`${id}-description`} className="min-w-0 flex-1 truncate text-caption text-ink-2" title={description}>
            {description}
          </span>
        )}
      </span>
      {notes.length > 0 && (
        <span id={`${id}-facts`} className="block">
          {notes.map((fact, i) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: plain text in a fixed order, with nothing to keep
            <span key={i} className="flex items-start gap-1.5 text-caption text-ink-2" title={fact.title}>
              {fact.warn && (
                <span className="mt-px flex">
                  <Warn />
                </span>
              )}
              <span className="min-w-0 break-words">{fact.text}</span>
            </span>
          ))}
        </span>
      )}
    </>
  )
  const box = 'block w-full min-w-0 rounded-control px-1 py-[5px] text-left'
  if (!opens) return <div className={`${box} select-text`}>{content}</div>
  const describedBy = [description && `${id}-description`, notes.length > 0 && `${id}-facts`].filter(Boolean).join(' ')
  return (
    <button
      type="button"
      aria-label={open}
      aria-describedby={describedBy || undefined}
      onClick={() => onOpen(opens)}
      className={`${box} hover:bg-[color-mix(in_srgb,var(--er-ink)_4%,transparent)]`}
    >
      {content}
    </button>
  )
}

function CouldNotRead({ entry, home }: { entry: Unread; home: string }) {
  return (
    <p className="flex gap-1.5 px-1 py-[3px] text-caption text-ink-2 select-text">
      <span className="mt-px flex">
        <Warn />
      </span>
      <span className="min-w-0 break-words">
        Couldn't read {tildify(entry.path, home)}: {entry.reason}
      </span>
    </p>
  )
}

function Label({ id, children }: { id: string; children: ReactNode }) {
  return (
    // The gap leaves room for the focus ring of the row under it.
    <p id={id} className="mb-1 px-1 text-caption font-medium break-words text-ink-2">
      {children}
    </p>
  )
}

const Partial = () => <p className="px-1 text-caption text-ink-2">There's more here than EnvRouter lists.</p>

const Warn = () => <StatusTile tone="warn" size={12} badge />
