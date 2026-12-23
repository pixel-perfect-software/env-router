import { useEffect, useState } from 'react'
import { errorMessage, listConfigFolders } from './api'
import type { AgentFolder } from './types'
import { useDebounced } from './useDebounced'

/**
 * What each agent's config folder holds, for the folders typed in a profile's form, saved or not. Asked when the form opens, 300 ms
 * after a path edit, and when the window gets focus back, since files change behind its back. The last answer stays while a new
 * one loads. It's never form state.
 */
export function useConfigFolders(toolPaths: Record<string, string>) {
  // A string, so an edit that changes no folder (a trailing space) asks nothing.
  const typed = JSON.stringify(
    Object.fromEntries(
      Object.entries(toolPaths)
        .map(([command, path]) => [command, path.trim()])
        .filter(([, path]) => path),
    ),
  )
  const asked = useDebounced(typed, 300)
  const [focused, setFocused] = useState(0)
  const [answer, setAnswer] = useState<{ folders: AgentFolder[]; error: string | null }>({ folders: [], error: null })
  const [loading, setLoading] = useState(true)
  // Loading for long enough to be worth saying.
  const [slow, setSlow] = useState(false)

  useEffect(() => {
    const again = () => setFocused((n) => n + 1)
    window.addEventListener('focus', again)
    return () => window.removeEventListener('focus', again)
  }, [])

  // biome-ignore lint/correctness/useExhaustiveDependencies: focus asks again for the same folders
  useEffect(() => {
    // A newer ask has replaced this one: its answer is dropped.
    let ignore = false
    setLoading(true)
    const timer = setTimeout(() => setSlow(true), 300)
    const done = (next: (last: AgentFolder[]) => { folders: AgentFolder[]; error: string | null }) => {
      if (ignore) return
      clearTimeout(timer)
      setAnswer((last) => next(last.folders))
      setLoading(false)
      setSlow(false)
    }
    listConfigFolders(JSON.parse(asked) as Record<string, string>).then(
      (folders) => done(() => ({ folders, error: null })),
      (err) => done((folders) => ({ folders, error: errorMessage(err) })),
    )
    return () => {
      ignore = true
      clearTimeout(timer)
    }
  }, [asked, focused])

  return { ...answer, loading, slow }
}
