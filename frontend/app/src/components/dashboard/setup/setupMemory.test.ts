import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  announcements,
  celebrations,
  memoryKey,
  readMemory,
  reconciled,
  resetMemoryCache,
  setupPhase,
  writeMemory,
  type SetupMemory,
} from './setupMemory'
import type { SetupStep, SetupStepKey } from './setupSteps'

const step = (key: SetupStepKey, overrides: Partial<SetupStep> = {}): SetupStep => ({
  key,
  done: false,
  known: true,
  optional: false,
  allowed: true,
  titleKey: 'dashboard:setup.station.title',
  textKey: 'dashboard:setup.station.text',
  ...(key.startsWith('objects:') ? { module: key.slice('objects:'.length) } : {}),
  ...overrides,
})

/** Module alpha, station, vehicle and the optional sensor, each done when listed. */
const stepsWith = (...done: SetupStepKey[]): SetupStep[] =>
  (['objects:alpha', 'station', 'vehicle', 'sensor'] as const).map((key) =>
    step(key, { done: done.includes(key), optional: key === 'sensor' }),
  )

const memory = (overrides: Partial<SetupMemory> = {}): SetupMemory => ({
  seen: [],
  known: ['objects:alpha', 'station', 'vehicle'],
  dismissed: false,
  finished: false,
  ...overrides,
})

describe('memoryKey', () => {
  it('keys the memory by user and organization', () => {
    expect(memoryKey('user-1', 'org-1')).toBe('ge.setupTown.user-1.org-1')
  })
})

describe('first visit', () => {
  it('neither celebrates nor announces anything', () => {
    const steps = stepsWith('station')

    expect(celebrations(null, steps)).toEqual([])
    expect(announcements(null, steps)).toEqual([])
  })

  it('shows the setup to a caller who may do an open step', () => {
    expect(setupPhase(null, stepsWith('station'))).toBe('setup')
  })

  it('hides the setup from a caller who may do none of the open steps', () => {
    const steps = stepsWith('station').map((s) => ({ ...s, allowed: false }))

    expect(setupPhase(null, steps)).toBe('hidden')
  })

  it('never shows a finale to a tenant that was set up before', () => {
    expect(setupPhase(null, stepsWith('objects:alpha', 'station', 'vehicle'))).toBe('hidden')
  })
})

describe('celebrations', () => {
  it('celebrates a newly done step once, in list order', () => {
    const steps = stepsWith('objects:alpha', 'station', 'sensor')

    expect(celebrations(memory({ seen: ['station'] }), steps)).toEqual(['objects:alpha', 'sensor'])
    expect(celebrations(memory({ seen: ['station', 'objects:alpha', 'sensor'] }), steps)).toEqual(
      [],
    )
  })

  it('does not celebrate a step whose state is unknown', () => {
    const steps = [step('station', { done: true, known: false }), step('vehicle')]

    expect(celebrations(memory(), steps)).toEqual([])
  })

  it('keeps a seen step that opens again from being celebrated a second time', () => {
    const seen = memory({ seen: ['vehicle'] })

    expect(celebrations(seen, stepsWith())).toEqual([])
    expect(celebrations(seen, stepsWith('vehicle'))).toEqual([])
  })
})

describe('setupPhase', () => {
  it('treats a step whose state is unknown as neither done nor open', () => {
    const steps = [
      step('objects:alpha', { done: true }),
      step('station', { known: false }),
      step('vehicle', { done: true }),
    ]

    expect(setupPhase(memory(), steps)).toBe('hidden')
  })

  it('keeps the setup for a caller who may do nothing but saw it before', () => {
    const steps = stepsWith('station').map((s) => ({ ...s, allowed: false }))

    expect(setupPhase(memory({ seen: ['station'] }), steps)).toBe('setup')
  })

  it('shows the finale once every mandatory step is done after an unfinished setup was seen', () => {
    const steps = stepsWith('objects:alpha', 'station', 'vehicle')

    expect(setupPhase(memory({ seen: ['objects:alpha', 'station'] }), steps)).toBe('finale')
  })

  it('shows no finale when every mandatory step was already seen done', () => {
    const steps = stepsWith('objects:alpha', 'station', 'vehicle')

    expect(setupPhase(memory({ seen: ['objects:alpha', 'station', 'vehicle'] }), steps)).toBe(
      'hidden',
    )
  })

  it('does not wait for the optional step', () => {
    const steps = stepsWith('objects:alpha', 'station', 'vehicle')

    expect(setupPhase(memory({ seen: ['station'] }), steps)).toBe('finale')
  })

  it('hides a dismissed or finished setup', () => {
    const open = stepsWith('station')
    const done = stepsWith('objects:alpha', 'station', 'vehicle')

    expect(setupPhase(memory({ dismissed: true }), open)).toBe('hidden')
    expect(setupPhase(memory({ finished: true }), done)).toBe('hidden')
  })
})

describe('return of the setup', () => {
  const withBeta = (...done: SetupStepKey[]) => [
    ...stepsWith(...done),
    step('objects:beta', { done: done.includes('objects:beta') }),
  ]

  it('reopens a closed setup for a new module and announces it', () => {
    const closed = memory({ seen: ['objects:alpha', 'station'], dismissed: true, finished: true })
    const steps = withBeta('objects:alpha', 'station', 'vehicle')

    const memoryNow = reconciled(closed, steps)

    expect(memoryNow).toMatchObject({ dismissed: false, finished: false })
    expect(setupPhase(memoryNow, steps)).toBe('setup')
    expect(announcements(memoryNow, steps)).toEqual(['objects:beta'])
  })

  it('keeps a closed setup hidden when a known step opens again', () => {
    const closed = memory({ seen: ['objects:alpha', 'station', 'vehicle'], dismissed: true })
    const steps = stepsWith('objects:alpha', 'station')

    const memoryNow = reconciled(closed, steps)

    expect(memoryNow).toBe(closed)
    expect(setupPhase(memoryNow, steps)).toBe('hidden')
  })

  it('does not reopen for a new module whose step is already done', () => {
    const finished = memory({ seen: ['objects:alpha', 'station', 'vehicle'], finished: true })

    expect(
      reconciled(finished, withBeta('objects:alpha', 'objects:beta', 'station', 'vehicle')),
    ).toBe(finished)
  })

  it('announces nothing while no step is known yet', () => {
    expect(announcements(memory({ known: [] }), withBeta())).toEqual([])
  })

  it('announces only module steps', () => {
    const steps = [...withBeta(), step('modules')]

    expect(announcements(memory(), steps)).toEqual(['objects:beta'])
  })
})

describe('storage', () => {
  afterEach(() => {
    vi.restoreAllMocks()
    localStorage.clear()
    resetMemoryCache()
  })

  it('reads what it wrote', () => {
    const stored = memory({ seen: ['station'] })
    writeMemory('ge.setupTown.u.roundtrip', stored)

    expect(readMemory('ge.setupTown.u.roundtrip')).toEqual(stored)
  })

  it('reads nothing for an absent, broken or malformed entry', () => {
    localStorage.setItem('ge.setupTown.u.broken', '{"seen": [')
    localStorage.setItem('ge.setupTown.u.malformed', JSON.stringify({ seen: 'station' }))

    expect(readMemory('ge.setupTown.u.absent')).toBeNull()
    expect(readMemory('ge.setupTown.u.broken')).toBeNull()
    expect(readMemory('ge.setupTown.u.malformed')).toBeNull()
  })

  it('reads nothing when the storage cannot be read', () => {
    vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
      throw new Error('denied')
    })

    expect(readMemory('ge.setupTown.u.denied')).toBeNull()
  })

  it('keeps a memory it could not store until the page reloads', () => {
    vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
      throw new Error('quota')
    })
    const dismissed = memory({ dismissed: true })

    expect(() => writeMemory('ge.setupTown.u.full', dismissed)).not.toThrow()
    expect(readMemory('ge.setupTown.u.full')).toEqual(dismissed)
  })

  it('forgets an unsaved memory once the cache is reset', () => {
    vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
      throw new Error('quota')
    })
    writeMemory('ge.setupTown.u.reset', memory({ dismissed: true }))

    resetMemoryCache()

    expect(readMemory('ge.setupTown.u.reset')).toBeNull()
  })
})
