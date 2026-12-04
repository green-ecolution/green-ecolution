import { Suspense } from 'react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { act, render, screen } from '@testing-library/react'
import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import type { ModuleManifest, ModuleTown } from '@green-ecolution/module-kit/modules/types'
import { probeModule, probeSetupStep } from '@green-ecolution/module-kit/testing/probeManifest'
import { useTownParts } from './useTownParts'

const parts: TownModuleParts = { Objects: () => null, Truck: () => null, Work: () => null }

const moduleWith = (load: ModuleTown['load']): ModuleManifest => {
  const setupStep = probeSetupStep('alpha')
  return probeModule('alpha', {
    dashboard: { setupStep: { ...setupStep, town: { ...setupStep.town!, load } } },
  })
}

function Parts({ manifests }: { manifests: readonly ModuleManifest[] }) {
  return <p>{Object.keys(useTownParts(manifests)).join(',') || 'none'}</p>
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

    expect(await screen.findByText('alpha')).toBeInTheDocument()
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
    expect(await screen.findByText('alpha')).toBeInTheDocument()
    expect(load).toHaveBeenCalledTimes(2)
  })
})
