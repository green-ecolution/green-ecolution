import { parseISO } from 'date-fns'

/**
 * The client serialises a `Date` as its UTC date (`toISOString`), so a local
 * midnight east of UTC would send the day before. Pinned to UTC midnight, a
 * local calendar day goes out as that day.
 */
export const utcCalendarDay = (day: Date): Date =>
  new Date(Date.UTC(day.getFullYear(), day.getMonth(), day.getDate()))

/** A plan's date is a calendar day; read as an instant it shifts west of UTC. */
export const planDay = (date: string): Date => parseISO(date.slice(0, 10))
