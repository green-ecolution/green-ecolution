import { createContext, type RefObject } from 'react'

/** Whether the pointer is over the whole setup card, list included; the town reads it. */
export const SetupPointerContext = createContext<RefObject<boolean> | null>(null)
