import { useState } from 'react'
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, userEvent, waitFor } from '@green-ecolution/module-kit/testing/utils'
import type { Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'
import type {
  OrganizationModuleResponse,
  OrganizationModulesResponse,
  OrganizationResponse,
  OrganizationSettingsResponse,
} from '@green-ecolution/module-kit/api/backendApi'
import type {
  UpdateOrganizationModulesVariables,
  UpdateSettingsVariables,
} from '@/hooks/useSettingsMutations'
import { defineSettingsSection } from '@green-ecolution/module-kit/modules/settings'
import type { ModuleManifest, ModuleSettingsDraft } from '@green-ecolution/module-kit/modules/types'
import {
  probeInventoryModule,
  probeModule,
  probeTaskModule,
} from '@green-ecolution/module-kit/testing/probeManifest'

const BASE_ORGS: OrganizationResponse[] = [
  { id: 'root', name: 'Stadt Flensburg', memberCount: 1 },
  { id: 'amt', name: 'Grünflächenamt', memberCount: 3, parentId: 'root' },
  { id: 'nord', name: 'Stadtgärtnerei Nord', memberCount: 4, parentId: 'amt' },
]

const modulesOf = (
  rows: Partial<OrganizationModuleResponse>[] = [{}],
): OrganizationModulesResponse => ({
  modules: rows.map((row) => ({
    key: 'probe',
    kind: 'task',
    ownEnabled: row.enabled ?? true,
    requiredBy: [],
    enabled: true,
    switchable: true,
    ...row,
  })),
})

const settingsOf = (): OrganizationSettingsResponse => ({
  sensorOfflineAfterSecs: { value: 86_400, inheritedValue: 86_400 },
  defectStreak: { value: 3, inheritedValue: 3 },
  mapView: {
    value: { center: [54.7923, 9.4358] },
    inheritedValue: { center: [54.7923, 9.4358] },
  },
})

let settingsMap: Record<string, OrganizationSettingsResponse> = {}
let modulesMap: Record<string, OrganizationModulesResponse> = {}

const context = vi.hoisted((): { orgId: string; perms: Permissions } => ({
  orgId: 'nord',
  perms: 'unrestricted',
}))

vi.mock('./useSettingsOrganization', () => ({
  useSettingsOrganization: () => ({
    orgId: context.orgId,
    organizations: BASE_ORGS,
    perms: context.perms,
    can: (required: readonly string[]) =>
      context.perms === 'unrestricted' ||
      required.length === 0 ||
      required.some((p) => (context.perms as Set<string>).has(p)),
  }),
}))

// A module whose section is one text field; 'invalid' stands for a value its
// validator refuses, so the page's dirty/valid bookkeeping can be watched.
interface ProbeDraft extends ModuleSettingsDraft {
  value: string
  setValue: (value: string) => void
}

const calls: unknown[][] = []
const probeSave = vi.fn((_orgId: string, _value: string) => {
  calls.push(['probe-values'])
  return Promise.resolve()
})
const probeLoadError = vi.fn((): unknown => null)

// Like a real module draft, it starts over for another organization.
const useProbeDraft = (organizationId: string, { enabled }: { enabled: boolean }): ProbeDraft => {
  const [edit, setEdit] = useState({ organizationId, value: '' })
  const value = edit.organizationId === organizationId ? edit.value : ''
  const valid = value !== 'invalid'
  return {
    loading: !enabled,
    loadError: probeLoadError(),
    dirty: valid && value !== '',
    valid,
    reset: () => setEdit({ organizationId, value: '' }),
    save: () => probeSave(organizationId, value),
    value,
    setValue: (next) => setEdit({ organizationId, value: next }),
  }
}

const probeManifest: ModuleManifest = {
  ...probeModule('probe'),
  settingsSection: defineSettingsSection<ProbeDraft>({
    useDraft: useProbeDraft,
    Section: ({ draft, locked }) => (
      <div>
        <label>
          Probewert
          <input
            value={draft.value}
            disabled={locked}
            onChange={(event) => draft.setValue(event.target.value)}
          />
        </label>
      </div>
    ),
  }),
}

const lockedManifest: ModuleManifest = { ...probeManifest, key: 'locked' }

vi.mock('@green-ecolution/module-kit/modules/registry', () => ({
  moduleManifests: [probeManifest, lockedManifest, probeInventoryModule(), probeTaskModule()],
}))

const updateSettingsMutate = vi.fn((_vars: UpdateSettingsVariables) => Promise.resolve())
const updateModulesMutate = vi.fn((vars: UpdateOrganizationModulesVariables) => {
  calls.push(['modules', vars.modules])
  return Promise.resolve()
})
vi.mock('@/hooks/useSettingsMutations', async () => ({
  ...(await vi.importActual<typeof import('@/hooks/useSettingsMutations')>(
    '@/hooks/useSettingsMutations',
  )),
  useSettingsMutations: () => ({
    updateSettings: { mutateAsync: updateSettingsMutate, isPending: false },
  }),
  useUpdateOrganizationModules: () => ({ mutateAsync: updateModulesMutate, isPending: false }),
}))

const showToast = vi.fn()
vi.mock('@green-ecolution/module-kit/hooks/createToast', () => ({ default: () => showToast }))

const blocker = vi.hoisted(() => ({
  status: 'idle',
  shouldBlockFn: undefined as (() => boolean) | undefined,
}))
const blockerProceed = vi.fn()
const blockerReset = vi.fn()
vi.mock('@tanstack/react-router', () => ({
  useBlocker: (options: { shouldBlockFn: () => boolean }) => {
    blocker.shouldBlockFn = options.shouldBlockFn
    return { status: blocker.status, proceed: blockerProceed, reset: blockerReset }
  },
}))

const settingsError = vi.fn((): unknown => null)
const modulesError = vi.fn((): unknown => null)

vi.mock('@tanstack/react-query', async () => {
  const actual =
    await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query')
  return {
    ...actual,
    useQuery: (options: { queryKey: unknown[]; enabled?: boolean }) => {
      const [scope, second, third] = options.queryKey
      if (scope === 'organizations' && third === 'modules') {
        const data = options.enabled === false ? undefined : modulesMap[second as string]
        return { data, isLoading: false, error: modulesError() }
      }
      if (scope === 'organizations' && third === 'settings') {
        const data = options.enabled === false ? undefined : settingsMap[second as string]
        return { data, isLoading: false, error: settingsError() }
      }
      return { data: undefined, isLoading: false }
    },
  }
})

const { default: OrganizationAreasPage } = await import('./OrganizationAreasPage')

const renderPage = () => render(<OrganizationAreasPage />)

describe('OrganizationAreasPage', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    calls.length = 0
    context.orgId = 'nord'
    context.perms = 'unrestricted'
    settingsMap = Object.fromEntries(BASE_ORGS.map((org) => [org.id, settingsOf()]))
    modulesMap = Object.fromEntries(BASE_ORGS.map((org) => [org.id, modulesOf()]))
    blocker.status = 'idle'
    blocker.shouldBlockFn = undefined
    settingsError.mockReturnValue(null)
    modulesError.mockReturnValue(null)
    probeLoadError.mockReturnValue(null)
  })

  const renderLoaded = async () => {
    const view = renderPage()
    await screen.findByRole('heading', { name: 'Aufgabenbereiche', level: 2 })
    return view
  }

  it('names the organization in the intro', async () => {
    context.orgId = 'amt'
    await renderLoaded()
    expect(
      screen.getByText(/Schalte ein, was zu den Aufgaben von Grünflächenamt gehört/),
    ).toBeInTheDocument()
  })

  it('shows a card per module and the sensors card', async () => {
    await renderLoaded()
    expect(await screen.findByRole('switch', { name: 'Probe' })).toBeChecked()
    expect(screen.getByText('Eingeschaltet')).toBeInTheDocument()
    expect(screen.getByRole('heading', { name: 'Sensoren' })).toBeInTheDocument()
    expect(screen.getByLabelText('Sensor gilt als offline nach')).toHaveValue(24)
  })

  it('carries no inheritance vocabulary', async () => {
    await renderLoaded()
    await screen.findByRole('switch', { name: 'Probe' })
    expect(
      screen.queryByText(
        /erben|Eigenen Wert|Untereinheiten|Zuletzt geändert|Geerbt|Vorgabe der Instanz/,
      ),
    ).toBeNull()
  })

  it('shows a module\u2019s fields as soon as it is switched on in the draft', async () => {
    modulesMap.nord = modulesOf([{ enabled: false }])
    await renderLoaded()
    expect(screen.queryByLabelText('Probewert')).toBeNull()
    await userEvent.click(await screen.findByRole('switch', { name: 'Probe' }))
    expect(await screen.findByLabelText('Probewert')).toBeInTheDocument()
  })

  it('saves in three phases: switch on, values, switch off', async () => {
    modulesMap.nord = modulesOf([
      { key: 'probe', enabled: false },
      { key: 'other', enabled: true },
    ])
    await renderLoaded()
    await userEvent.click(await screen.findByRole('switch', { name: 'Probe' }))
    await userEvent.click(screen.getByRole('switch', { name: 'other' }))
    await userEvent.type(await screen.findByLabelText('Probewert'), 'x')
    await userEvent.click(screen.getByRole('button', { name: 'Speichern' }))
    await waitFor(() => expect(calls).toHaveLength(3))
    expect(calls).toEqual([
      ['modules', { probe: true }],
      ['probe-values'],
      ['modules', { other: false }],
    ])
  })

  it('writes no module values for a module switched off in the same save', async () => {
    await renderLoaded()
    await userEvent.type(await screen.findByLabelText('Probewert'), 'x')
    await userEvent.click(screen.getByRole('switch', { name: 'Probe' }))
    await userEvent.click(screen.getByRole('button', { name: 'Speichern' }))
    await waitFor(() => expect(calls).toHaveLength(1))
    expect(calls).toEqual([['modules', { probe: false }]])
    expect(probeSave).not.toHaveBeenCalled()
  })

  it('shows the state without a switch where the organization follows its tenant', async () => {
    modulesMap.nord = modulesOf([{ switchable: false }])
    await renderLoaded()
    expect(
      await screen.findByText('Diesen Aufgabenbereich schaltet die übergeordnete Organisation.'),
    ).toBeInTheDocument()
    expect(screen.getByText('Eingeschaltet')).toBeInTheDocument()
    expect(screen.queryByRole('switch', { name: 'Probe' })).toBeNull()
  })

  describe('with an inventory and a task on it', () => {
    beforeEach(() => {
      modulesMap.nord = modulesOf([
        { key: 'chore', kind: 'task', buildsOn: 'stock' },
        { key: 'stock', kind: 'inventory', ownEnabled: false, requiredBy: ['chore'] },
      ])
    })

    it('groups the cards, inventory first', async () => {
      await renderLoaded()
      expect(
        screen.getAllByRole('heading', { level: 3 }).map((heading) => heading.textContent),
      ).toEqual(['Bestand', 'Aufgabenbereiche', 'Sensoren'])
      expect(
        screen.getAllByRole('heading', { level: 4 }).map((heading) => heading.textContent),
      ).toEqual(['Bestand', 'Aufgabe'])
    })

    it('names what a task builds on', async () => {
      await renderLoaded()
      expect(screen.getByText('Baut auf Bestand auf')).toBeInTheDocument()
    })

    it('shows a carried inventory fixed on with the task that needs it', async () => {
      await renderLoaded()
      const inventory = screen.getByRole('switch', { name: 'Bestand' })
      expect(inventory).toBeChecked()
      expect(inventory).toBeDisabled()
      expect(screen.getByText('Benötigt von Aufgabe')).toBeInTheDocument()
      expect(screen.getByRole('switch', { name: 'Aufgabe' })).toBeChecked()
    })

    it('frees the inventory switch once the task is off and keeps it on request', async () => {
      await renderLoaded()
      await userEvent.click(screen.getByRole('switch', { name: 'Aufgabe' }))
      const inventory = await screen.findByRole('switch', { name: 'Bestand' })
      expect(inventory).not.toBeChecked()
      expect(screen.queryByText('Benötigt von Aufgabe')).toBeNull()
      await userEvent.click(inventory)
      await userEvent.click(screen.getByRole('button', { name: 'Speichern' }))
      await waitFor(() => expect(calls).toHaveLength(2))
      expect(calls).toEqual([
        ['modules', { stock: true }],
        ['modules', { chore: false }],
      ])
    })
  })

  it('shows no group heading with tasks only', async () => {
    await renderLoaded()
    await screen.findByRole('switch', { name: 'Probe' })
    expect(screen.queryByRole('heading', { name: 'Bestand' })).toBeNull()
    expect(screen.getAllByRole('heading', { name: 'Aufgabenbereiche' })).toHaveLength(1)
  })

  it('shows no card for a module the response does not list', async () => {
    modulesMap.nord = modulesOf([{ key: 'probe' }])
    await renderLoaded()
    await screen.findByRole('switch', { name: 'Probe' })
    expect(screen.getAllByRole('switch', { name: 'Probe' })).toHaveLength(1)
  })

  it('keeps save disabled while a value is invalid and explains it at the field', async () => {
    await renderLoaded()
    const field = await screen.findByLabelText('Sensor gilt als auffällig nach')
    await userEvent.clear(field)
    await userEvent.type(field, '2.5')
    expect(screen.getByRole('alert')).toHaveTextContent('Die Anzahl muss eine ganze Zahl sein.')
    expect(screen.getByRole('button', { name: 'Speichern' })).toBeDisabled()
  })

  it('is read-only without setting:update', async () => {
    context.perms = new Set(['setting:read'])
    await renderLoaded()
    expect(await screen.findByRole('switch', { name: 'Probe' })).toBeDisabled()
    expect(screen.getByLabelText('Sensor gilt als offline nach')).toBeDisabled()
    expect(screen.queryByRole('button', { name: 'Speichern' })).toBeNull()
    expect(
      screen.getByText('Du kannst die Aufgabenbereiche ansehen, aber nicht ändern.'),
    ).toBeInTheDocument()
  })

  // An invalid draft builds no request, so `dirty` alone would let the typed
  // value disappear on the way out.
  it('still asks before leaving with an invalid module value typed', async () => {
    await renderLoaded()
    expect(blocker.shouldBlockFn?.()).toBe(false)
    await userEvent.type(await screen.findByLabelText('Probewert'), 'invalid')
    expect(blocker.shouldBlockFn?.()).toBe(true)
  })

  it('reports a failed settings load instead of hiding the cards', async () => {
    settingsError.mockReturnValue({ response: { status: 403 } })
    await renderLoaded()
    expect(screen.getByRole('alert')).toHaveTextContent(
      /Aufgabenbereiche dieser Organisation nicht/,
    )
  })

  it('reports a failed module switch load instead of hiding the cards', async () => {
    modulesError.mockReturnValue({ response: { status: 500 } })
    await renderLoaded()
    expect(screen.getByRole('alert')).toHaveTextContent(/konnten nicht geladen werden/)
  })
})
