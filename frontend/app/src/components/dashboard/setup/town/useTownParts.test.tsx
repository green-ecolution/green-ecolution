import { Suspense } from 'react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { act, render, screen } from '@testing-library/react'
import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import type { ModuleManifest, ModuleTown } from '@green-ecolution/module-kit/modules/types'
import {
  probeModule,
  probeSetupStep,
  probeTaskModule,
} from '@green-ecolution/module-kit/testing/probeManifest'
import { useTownParts } from './useTownParts'

const parts: TownModuleParts = { Objects: () => null, Truck: () => null, Work: () => null }

const moduleWith = (load: ModuleTown['load']): ModuleManifest => {
  const setupStep = probeSetupStep('alpha')
  return probeModule('alpha', {
    dashboard: { setupStep: { ...setupStep, town: { ...setupStep.town!, load } } },
  })
}

function Parts({ manifests }: { manifests: readonly ModuleManifest[] }) {
  const found = useTownParts(manifests)
  const text = Object.entries(found)
    .map(([key, { Truck, Work }]) => `${key}${Truck ? '+truck' : ''}${Work ? '+work' : ''}`)
    .join(',')
  return <p>{text || 'none'}</p>
}

const renderParts = (manifests: readonly ModuleManifest[]) =>
  act(() =>
    Promise.resolve(
      render(
        <Suspense fallback={null}>
          <Parts manifests={manifests} />
        </Suspense>,
      ),
    ),
  )

afterEach(() => {
  vi.restoreAllMocks()
})

describe('useTownParts', () => {
  it('loads the parts of a module once while it stays mounted', async () => {
    const load = vi.fn(() => Promise.resolve(parts))
    const manifests = [moduleWith(load)]
    const { rerender } = await renderParts(manifests)

    expect(await screen.findByText('alpha+truck+work')).toBeInTheDocument()
    rerender(
      <Suspense fallback={null}>
        <Parts manifests={manifests} />
      </Suspense>,
    )
    expect(load).toHaveBeenCalledTimes(1)
  })

  it('leaves a module out whose load fails and tries again on the next mount', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => undefined)
    const load = vi
      .fn<ModuleTown['load']>()
      .mockRejectedValueOnce(new Error('chunk failed'))
      .mockResolvedValue(parts)
    const manifests = [moduleWith(load)]

    const first = await renderParts(manifests)
    expect(await screen.findByText('none')).toBeInTheDocument()
    expect(load).toHaveBeenCalledTimes(1)
    first.unmount()

    await renderParts(manifests)
    expect(await screen.findByText('alpha+truck+work')).toBeInTheDocument()
    expect(load).toHaveBeenCalledTimes(2)
  })

  describe('with an inventory', () => {
    const objectsOnly: TownModuleParts = { Objects: () => null }
    const inventory = (load: ModuleTown['load'] = () => Promise.resolve(objectsOnly)) => {
      const setupStep = probeSetupStep('stock')
      return probeModule('stock', {
        kind: { type: 'inventory' },
        dashboard: { setupStep: { ...setupStep, town: { ...setupStep.town!, load } } },
      })
    }
    const task = (
      key: string,
      order: number,
      town?: () => Promise<Pick<TownModuleParts, 'Truck' | 'Work'>>,
    ): ModuleManifest => {
      const base = probeTaskModule()
      return {
        ...base,
        key,
        order,
        objectContributions: [{ ...base.objectContributions![0]!, town }],
      }
    }
    const withTruck = (extra: Pick<TownModuleParts, 'Truck' | 'Work'>) => () =>
      Promise.resolve(extra)

    it('the_town_merges_the_truck_of_an_active_task', async () => {
      const first = vi.fn(withTruck({ Truck: () => null, Work: () => null }))
      const second = vi.fn(withTruck({ Work: () => null }))
      await renderParts([inventory(), task('later', 5, second), task('chore', 1, first)])

      expect(await screen.findByText('stock+truck+work')).toBeInTheDocument()
      expect(first).toHaveBeenCalledTimes(1)
      expect(second).not.toHaveBeenCalled()
    })

    it('no_truck_while_the_task_is_off', async () => {
      await renderParts([inventory()])
      expect(await screen.findByText('stock')).toBeInTheDocument()
    })

    it('a_task_building_on_another_inventory_adds_nothing', async () => {
      const other = task('chore', 1, withTruck({ Truck: () => null }))
      other.kind = { type: 'task', buildsOn: 'elsewhere' }
      await renderParts([inventory(), other])
      expect(await screen.findByText('stock')).toBeInTheDocument()
    })

    it('the_inventorys_own_truck_wins', async () => {
      const own: TownModuleParts = { Objects: () => null, Truck: () => 'own' }
      const extra = { Truck: () => 'task', Work: () => null }
      await renderParts([
        inventory(() => Promise.resolve(own)),
        task('chore', 1, () => Promise.resolve(extra)),
      ])
      expect(await screen.findByText('stock+truck+work')).toBeInTheDocument()
    })

    it('a_failing_truck_load_leaves_the_objects', async () => {
      vi.spyOn(console, 'error').mockImplementation(() => undefined)
      await renderParts([
        inventory(),
        task('chore', 1, () => Promise.reject(new Error('chunk failed'))),
      ])
      expect(await screen.findByText('stock')).toBeInTheDocument()
    })
  })
})
