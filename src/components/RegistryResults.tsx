// The Official MCP Registry under the catalog's own entries: searched only once the user asks, then again as the query changes while
// the Catalog stays open. Entries are published by their authors and not reviewed, which the section says, and a pick opens the editor
// prefilled, as a catalog pick does.

import { useEffect, useState } from 'react'
import { errorMessage, searchRegistry } from '../lib/api'
import { draftFromRegistry, freeName, registryServerName, type ServerDraft, sameEndpoint } from '../lib/mcp'
import { type CatalogFilter, isLocal } from '../lib/mcpCatalog'
import { usePlatform } from '../lib/platform'
import { plural } from '../lib/text'
import type { McpServer, RegistryEntry, RegistryInput, RegistryRunner, RegistrySearch } from '../lib/types'
import { useDebounced } from '../lib/useDebounced'
import { useRoving } from '../lib/useRoving'
import { LocalIcon, RemoteIcon } from './icons'
import { ServerMark } from './ServerMark'
import { TransportNote } from './ServerSources'
import { Button, ChevronIcon, LockIcon, Mark, StatusTile } from './ui'

/** The registry's search matches names only, and refuses fewer characters than this (`mcp_registry::request_url`). */
const SHORTEST = 3

/** What runs a local entry, as its row names it. */
const RUNNER: Record<Exclude<RegistryRunner, 'remote'>, string> = { npm: 'npm', pypi: 'PyPI', oci: 'Container' }

/** The answer to the last search: what was asked, and what came back. */
type Answer = { query: string; result: RegistrySearch } | { query: string; error: string }

const isSecretInput = (input: RegistryInput) => input.field !== 'url' && input.secret

const SIGN_IN_LINE = "The registry doesn't say how its servers sign in: choose All or Secret to see them"

/** What an input reads as in the list of values to fill in: a name in mono, an argument by position, or the URL. */
function inputLabel(input: RegistryInput) {
  switch (input.field) {
    case 'env':
    case 'header':
      return input.name
    case 'arg':
      return `argument ${input.index + 1}`
    case 'url':
      return 'the URL'
  }
}

/** The entries EnvRouter can't add: "more" only when some are listed above. */
function skippedLine(skipped: number, listed: boolean) {
  const more = listed ? 'more ' : ''
  return skipped === 1
    ? `1 ${more}match that EnvRouter can't add: it runs another way, or its entry can't be read.`
    : `${skipped} ${more}matches that EnvRouter can't add: they run another way, or their entries can't be read.`
}

export function RegistrySection({
  filter,
  focusSearch,
  taken,
  library,
  onPick,
}: {
  filter: CatalogFilter
  /** Moves focus to the Catalog's search field, which a press here would otherwise leave when it replaces its own button. */
  focusSearch: () => void
  taken: string[]
  library: Record<string, McpServer>
  onPick: (draft: ServerDraft) => void
}) {
  const platform = usePlatform()
  const query = filter.query.trim()
  // How many times the user has asked: 0 until they do, so nothing leaves the machine before that; Try Again asks once more. The Catalog
  // closing unmounts this, which turns it off again.
  const [asked, setAsked] = useState(0)
  const [answer, setAnswer] = useState<Answer | null>(null)
  const settled = useDebounced(query, 400)

  useEffect(() => {
    if (asked === 0 || [...settled].length < SHORTEST) return
    // A slower answer to an earlier query never replaces a newer one.
    let ignore = false
    searchRegistry(settled).then(
      (result) => {
        if (!ignore) setAnswer({ query: settled, result })
      },
      (err: unknown) => {
        if (!ignore) setAnswer({ query: settled, error: errorMessage(err) })
      },
    )
    return () => {
      ignore = true
    }
  }, [asked, settled])

  const long = [...query].length >= SHORTEST
  const current = asked > 0 && long && settled === query && answer?.query === query ? answer : null
  const searching = asked > 0 && long && !current
  const signIn = filter.access === 'none' || filter.access === 'sign-in'
  const shown =
    current && 'result' in current && !signIn
      ? current.result.entries
          .filter((entry) => filter.where === 'all' || isLocal(entry.server) === (filter.where === 'local'))
          .filter((entry) => filter.access !== 'secret' || entry.inputs.some(isSecretInput))
      : []
  const rove = useRoving(shown.map((entry) => entry.registryName))
  const count = useDebounced(current && 'result' in current ? `${plural(shown.length, 'server', 'servers')} from the Official MCP Registry` : '', 400)
  // One live region: the count once it has held still, but what the screen says at once for a search, an error or a filter that hides all.
  const announced = searching
    ? 'Searching the Official MCP Registry…'
    : current && 'error' in current
      ? current.error
      : current && signIn
        ? SIGN_IN_LINE
        : count
  const names = new Set(taken)

  return (
    <div className="mt-4">
      {/* What the registry is doing, apart from the catalog's own count. */}
      <p role="status" className="sr-only">
        {announced}
      </p>
      {asked === 0 ? (
        long ? (
          <Button
            kind="plain"
            className="max-w-full min-w-0"
            onClick={() => {
              setAsked(1)
              focusSearch()
            }}
          >
            {/* One flex item, so the Button's gap doesn't open up inside the quote marks. */}
            <span className="flex min-w-0">
              <span className="shrink-0">Search the Official MCP Registry for “</span>
              <span className="truncate">{query}</span>
              <span className="shrink-0">”</span>
            </span>
          </Button>
        ) : (
          <p className="text-small text-ink-2 italic">Type {SHORTEST} or more characters to search the Official MCP Registry too</p>
        )
      ) : (
        <>
          <p className="mb-2 text-caption text-ink-2">
            Data from the Official MCP Registry. Entries are published by their authors and aren't reviewed by EnvRouter.
          </p>
          {!long ? (
            <p className="text-small text-ink-2 italic">Type {SHORTEST} or more characters to search the Official MCP Registry</p>
          ) : searching ? (
            <p className="flex items-center gap-2 text-small text-ink-2">
              <Mark kind="pending" />
              Searching the Official MCP Registry…
            </p>
          ) : current && 'error' in current ? (
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1 rounded-[8px] bg-well py-1.5 pr-2 pl-3">
              <p className="flex min-w-0 flex-1 items-start gap-1.5 text-small text-ink-2 select-text">
                <span className="mt-px">
                  <StatusTile tone="problem" size={14} />
                </span>
                {current.error}
              </p>
              <Button
                kind="plain"
                onClick={() => {
                  // Without the old answer the section shows it's searching again.
                  setAnswer(null)
                  setAsked((n) => n + 1)
                  focusSearch()
                }}
              >
                Try Again
              </Button>
            </div>
          ) : signIn ? (
            <p className="text-small text-ink-2 italic">{SIGN_IN_LINE}</p>
          ) : (
            current &&
            'result' in current && (
              <>
                {shown.length === 0 ? (
                  <p className="rounded-[8px] bg-well px-3 py-1.5 text-small text-ink-2 italic">
                    No registry servers {current.result.entries.length === 0 ? `have “${query}” in their name` : 'match these filters'}
                  </p>
                ) : (
                  <ul aria-label="Official MCP Registry servers" className="rounded-[8px] bg-well" {...rove.container}>
                    {shown.map((entry) => (
                      <RegistryRow
                        key={entry.registryName}
                        entry={entry}
                        tabIndex={rove.tabIndex(entry.registryName)}
                        added={Object.values(library).some((server) => sameEndpoint(server, entry.server))}
                        secretStore={platform.secretStore}
                        onPick={() => onPick(draftFromRegistry(freeName(registryServerName(entry.registryName), names), entry))}
                      />
                    ))}
                  </ul>
                )}
                {current.result.more && <p className="mt-2 text-caption text-ink-2">More servers match; add words to narrow it.</p>}
                {current.result.skipped > 0 && (
                  <p className="mt-2 text-caption text-ink-2">{skippedLine(current.result.skipped, shown.length > 0)}</p>
                )}
              </>
            )
          )}
        </>
      )}
    </div>
  )
}

function RegistryRow({
  entry,
  tabIndex,
  added,
  secretStore,
  onPick,
}: {
  entry: RegistryEntry
  tabIndex: number
  /** The same server is already in the library. */
  added: boolean
  secretStore: string
  onPick: () => void
}) {
  const name = registryServerName(entry.registryName)
  const local = entry.runner !== 'remote' || isLocal(entry.server)
  const secret = entry.inputs.some(isSecretInput)
  const values = entry.inputs.filter((input) => !isSecretInput(input))
  return (
    <li data-rove-id={entry.registryName} className="[&+&]:hair-t">
      <button
        type="button"
        data-rove
        tabIndex={tabIndex}
        onClick={onPick}
        className="group/row flex w-full items-start gap-2.5 rounded-control px-3 py-2 text-left hover:bg-[color-mix(in_srgb,var(--er-ink)_4%,transparent)]"
      >
        <ServerMark name={name} server={entry.server} size={28} />
        <span className="min-w-0 flex-1">
          <span className="flex flex-wrap items-center gap-x-2.5 gap-y-0.5">
            <span className="font-medium">{entry.title ?? name}</span>
            <span className="flex items-center gap-1 text-caption text-ink-2">
              {local ? <LocalIcon /> : <RemoteIcon />}
              {entry.runner === 'remote' ? (local ? 'Runs locally' : 'Hosted') : `Runs locally · ${RUNNER[entry.runner]}`}
            </span>
            {secret && (
              <span className="flex items-center gap-1 text-caption text-ink-2" title={`Kept in the ${secretStore}`}>
                <LockIcon />
                Needs a secret
              </span>
            )}
            {values.length > 0 && <span className="text-caption text-ink-2">Needs values</span>}
            {added && <span className="ml-auto text-caption text-ink-2">In the library</span>}
          </span>
          {entry.description && <span className="block text-small text-ink-2">{entry.description}</span>}
          <span className="flex font-mono text-caption text-ink-2" title={`${entry.registryName} ${entry.version}`}>
            <span className="min-w-0 truncate">{entry.registryName}</span>
            <span className="shrink-0">&nbsp;{entry.version}</span>
          </span>
          {values.length > 0 && (
            <span className="mt-0.5 block text-caption text-ink-2">
              Fill in{' '}
              {values.map((input, i) => (
                <span key={inputLabel(input)}>
                  {i > 0 && ', '}
                  {input.field === 'env' || input.field === 'header' ? <span className="font-mono">{input.name}</span> : inputLabel(input)}
                </span>
              ))}{' '}
              after adding it
            </span>
          )}
          {entry.deprecated && (
            <span className="mt-0.5 flex items-start gap-1.5 text-caption text-ink-2">
              <span className="mt-px">
                <StatusTile tone="warn" size={14} />
              </span>
              <span>Deprecated by its publisher{entry.statusMessage ? `: ${entry.statusMessage}` : ''}</span>
            </span>
          )}
          <TransportNote transport={entry.server.transport} />
        </span>
        <span className="mt-[3px] text-ink-2 opacity-60 group-hover/row:opacity-100">
          <ChevronIcon />
        </span>
      </button>
    </li>
  )
}
