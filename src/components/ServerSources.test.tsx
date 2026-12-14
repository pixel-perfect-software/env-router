// The catalog and import, driven through the whole window against the dev mock (see `../dev/windowTest`).

import { fireEvent, screen, waitFor, within } from '@testing-library/react'
import { describe, expect, it } from 'provino'
import { open, spyOnInvoke } from '../dev/windowTest'

describe('the import review', () => {
  it('says an SSE server is deprecated and which agent skips it, before it is imported', async () => {
    const user = await open('?scenario=mcp&view=servers')
    await user.click(await screen.findByRole('button', { name: 'Paste JSON' }))
    const json =
      '{"mcpServers":{"old":{"type":"sse","url":"https://old.example.com/sse"},"fresh":{"type":"http","url":"https://fresh.example.com/mcp"}}}'
    fireEvent.change(await screen.findByLabelText('Server JSON'), { target: { value: json } })
    await user.click(screen.getByRole('button', { name: 'Continue' }))
    const review = within(await screen.findByRole('region', { name: 'Import servers' }))
    expect(review.getAllByText(/Deprecated in the MCP spec; Codex CLI doesn't load it\./)).toHaveLength(1)
  })

  it('shows a server saved under the name EnvRouter gave it as already in the library, not as a second copy', async () => {
    const user = await open('?scenario=mcp&view=servers')
    const review = async () => {
      await user.click(await screen.findByRole('button', { name: 'Import from Your Agents' }))
      return within(await screen.findByRole('region', { name: 'Import servers' }))
    }
    // Codex's `docs.search` isn't a name EnvRouter can use, so it comes in as `docs-search`.
    const first = await review()
    const row = async (view: typeof first) => (await view.findByText('docs-search', undefined, { timeout: 3000 })).closest('li') as HTMLElement
    expect(within(await row(first)).getByText(/isn't a name EnvRouter can use/)).toBeTruthy()
    await user.click(first.getByRole('button', { name: /^Import \d+ Servers$/ }))
    await waitFor(() => expect(screen.queryByRole('region', { name: 'Import servers' })).toBeNull())

    const again = await review()
    expect(within(await row(again)).getByText('In the library')).toBeTruthy()
    expect(again.queryByText('docs-search-2')).toBeNull()
  })
})

describe('the Official MCP Registry in the catalog', () => {
  const openCatalog = async (search: string) => {
    const user = await open(search)
    await user.click(await screen.findByRole('button', { name: 'Add from Catalog' }))
    const catalog = within(await screen.findByRole('region', { name: 'Server catalog' }))
    return { user, catalog }
  }

  it('asks nothing of the registry until the user says so, then opens a pick in the editor with its pin and its secret headed for the store', async () => {
    const { user, catalog } = await openCatalog('?scenario=mcp&view=servers')
    const invoked = spyOnInvoke()
    await user.type(catalog.getByRole('searchbox', { name: 'Search the catalog' }), 'brave')
    // Past the query's 400ms pause, when a search would already have gone out.
    await new Promise((resolve) => setTimeout(resolve, 500))
    expect(invoked.mock.calls.some(([command]) => command === 'search_mcp_registry')).toBe(false)
    expect(catalog.queryByText(/Data from the Official MCP Registry/)).toBeNull()

    await user.click(catalog.getByRole('button', { name: /^Search the Official MCP Registry for/ }))
    // The button that was pressed is gone, so focus goes back to the field rather than to the page.
    expect(document.activeElement).toBe(catalog.getByRole('searchbox', { name: 'Search the catalog' }))
    expect(catalog.getByText(/Data from the Official MCP Registry/)).toBeTruthy()
    const results = within(await catalog.findByRole('list', { name: 'Official MCP Registry servers' }))
    await user.click(results.getByRole('button', { name: /Brave Search/ }))

    const editor = within(await screen.findByRole('form', { name: 'New MCP server' }))
    expect((editor.getByLabelText('Name') as HTMLInputElement).value).toBe('brave-search-mcp-server')
    expect(editor.getByDisplayValue('@brave/brave-search-mcp-server@2.2.0')).toBeTruthy()
    expect(editor.getByRole('button', { name: 'Store BRAVE_API_KEY value in the Keychain on save' }).getAttribute('aria-pressed')).toBe('true')
  })

  it("says the registry is limiting requests, and keeps the catalog's own entries", async () => {
    const { user, catalog } = await openCatalog('?scenario=mcp&view=servers&registry=limited')
    await user.type(catalog.getByRole('searchbox', { name: 'Search the catalog' }), 'git')
    const curated = catalog.getAllByRole('button').filter((b) => b.hasAttribute('data-rove')).length
    expect(curated).toBeGreaterThan(0)

    await user.click(catalog.getByRole('button', { name: /^Search the Official MCP Registry for/ }))
    const limited = 'The Official MCP Registry is limiting requests from this network. Try again in a minute.'
    expect(await catalog.findByText(limited, { selector: 'p:not([role])' })).toBeTruthy()
    expect(catalog.getAllByRole('status').some((region) => region.textContent === limited)).toBe(true)
    expect(catalog.getAllByRole('button').filter((b) => b.hasAttribute('data-rove'))).toHaveLength(curated)
  })
})
