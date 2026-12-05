import { useEffect, useState, useSyncExternalStore, type RefObject } from 'react'

const subscribeVisibility = (onChange: () => void) => {
  document.addEventListener('visibilitychange', onChange)
  return () => document.removeEventListener('visibilitychange', onChange)
}
const documentVisible = () => document.visibilityState !== 'hidden'

/** False while the tab is in the background. */
export function useDocumentVisible(): boolean {
  return useSyncExternalStore(subscribeVisibility, documentVisible)
}

/** Whether the element intersects the viewport; without an observer it counts as on screen. */
export function useOnScreen(target: RefObject<HTMLElement | null>): boolean {
  const [onScreen, setOnScreen] = useState(true)
  useEffect(() => {
    const node = target.current
    if (!node || typeof IntersectionObserver === 'undefined') return
    const observer = new IntersectionObserver(([entry]) => setOnScreen(entry.isIntersecting))
    observer.observe(node)
    return () => observer.disconnect()
  }, [target])
  return onScreen
}
