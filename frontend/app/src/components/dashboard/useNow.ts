import { useState } from 'react'

/** The moment the component mounted; the start page reads its day once, not on every render. */
export function useNow(): Date {
  const [now] = useState(() => new Date())
  return now
}
