import { describe, it, expect, vi, beforeEach } from 'vitest'
import userEvent from '@testing-library/user-event'
import type { ReactNode } from 'react'
import { render, screen } from '@green-ecolution/module-kit/testing/utils'
import { probeManifest } from '@green-ecolution/module-kit/testing/planningManifest'
import { planResponse } from '@green-ecolution/module-kit/testing/plans'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'

vi.mock('@tanstack/react-router', () => ({
  Link: ({ children }: { children: ReactNode }) => <a>{children}</a>,
}))
vi.mock('@/hooks/useDownloadGpx', () => ({ useDownloadGpx: () => ({ mutate: vi.fn() }) }))
vi.mock('@green-ecolution/module-kit/lib/auth/useHasPermission', () => ({
  useHasPermission: () => false,
}))
vi.mock('@green-ecolution/module-kit/components/comments/CommentsSection', () => ({
  default: () => null,
}))
vi.mock('@tanstack/react-query', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@tanstack/react-query')>()
  return {
    ...actual,
    useSuspenseQuery: () => ({ data: { data: [] } }),
    useQuery: () => ({ data: [] }),
  }
})

const activeManifests = vi.fn((): ModuleManifest[] => [])
vi.mock('@green-ecolution/module-kit/modules/useActiveModules', () => ({
  useActiveModules: () => ({ manifests: activeManifests(), isActive: () => true }),
}))

const { default: PlanDashboard } = await import('./PlanDashboard')

describe('PlanDashboard', () => {
  beforeEach(() => {
    activeManifests.mockReturnValue([probeManifest('beta'), probeManifest('alpha')])
  })

  it('renders the summary and the stop list of the plan module', async () => {
    const user = userEvent.setup()
    render(<PlanDashboard plan={planResponse({ module: 'alpha' })} />)

    expect(await screen.findByTestId('plan-summary-alpha')).toBeInTheDocument()
    expect(screen.queryByTestId('plan-summary-beta')).not.toBeInTheDocument()

    await user.click(screen.getByRole('tab', { name: 'Prüfstopps' }))
    expect(await screen.findByTestId('stop-list-alpha')).toBeInTheDocument()
    expect(screen.queryByTestId('stop-list-beta')).not.toBeInTheDocument()
  })

  it('leaves the module parts out when the plan module is not active', () => {
    activeManifests.mockReturnValue([probeManifest('beta')])
    render(<PlanDashboard plan={planResponse({ module: 'alpha' })} />)

    expect(screen.queryByTestId('plan-summary-beta')).not.toBeInTheDocument()
    expect(screen.queryByTestId('plan-summary-alpha')).not.toBeInTheDocument()
    expect(screen.queryByRole('tab', { name: 'Prüfstopps' })).not.toBeInTheDocument()
  })
})
