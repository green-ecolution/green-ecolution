import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { render, screen, within } from '@testing-library/react'
import { getI18n } from 'react-i18next'
import { Droplets } from 'lucide-react'
import type { I18nKey, ModuleManifest } from '@/modules/types'
import SensorMeasurementProfile from './SensorMeasurementProfile'
import type { Sensor } from '@/api/backendApi'

const { useQueryMock, activeManifests } = vi.hoisted(() => ({
  useQueryMock: vi.fn(),
  activeManifests: { current: [] as ModuleManifest[] },
}))

vi.mock('@tanstack/react-query', () => ({
  useQuery: useQueryMock,
  queryOptions: (options: unknown) => options,
}))

vi.mock('@/modules/useActiveModules', () => ({
  useActiveModules: () => ({ manifests: activeManifests.current, isActive: () => true }),
}))

const probe = {
  key: 'probe',
  order: 0,
  abilities: [
    {
      ability: 'probe_moisture',
      labelKey: 'probe:ability.moisture' as I18nKey,
      icon: Droplets,
      depthColor: (_depthCm: number, index: number) => ['#000001', '#000002'][index],
    },
  ],
} as unknown as ModuleManifest

const sensor = { id: 'eui-test', model: { id: 'model-1', name: 'SMT100' } } as Sensor

const withAbilities = (abilities: { ability: string; unit: string; depthCm: number }[]) =>
  useQueryMock.mockReturnValue({ data: { abilities }, isLoading: false, isError: false })

const depthRows = () =>
  screen.getAllByRole('listitem').filter((li) => li.parentElement?.tagName === 'OL')

describe('SensorMeasurementProfile', () => {
  beforeAll(() => {
    getI18n().addResourceBundle('de', 'probe', { ability: { moisture: 'Feuchte' } })
  })

  beforeEach(() => {
    activeManifests.current = [probe]
  })

  it('lists each depth once, shallowest first, with everything measured there', () => {
    withAbilities([
      { ability: 'probe_moisture', unit: 'percent', depthCm: 80 },
      { ability: 'probe_moisture', unit: 'percent', depthCm: 40 },
      { ability: 'temperature', unit: 'celsius', depthCm: 40 },
    ])

    render(<SensorMeasurementProfile sensor={sensor} />)

    const [surface, shallow, deep] = depthRows()
    expect(surface).toHaveTextContent('Bodenoberfläche')
    expect(shallow).toHaveTextContent('40 cm')
    expect(within(shallow).getByText('Feuchte')).toBeInTheDocument()
    expect(within(shallow).getByText('Temperatur')).toBeInTheDocument()
    expect(deep).toHaveTextContent('80 cm')
    expect(within(deep).queryByText('Temperatur')).not.toBeInTheDocument()
  })

  it('colours a depth the way the declaring module draws its curve', () => {
    withAbilities([
      { ability: 'probe_moisture', unit: 'percent', depthCm: 80 },
      { ability: 'probe_moisture', unit: 'percent', depthCm: 40 },
      { ability: 'temperature', unit: 'celsius', depthCm: 10 },
    ])

    const { container } = render(<SensorMeasurementProfile sensor={sensor} />)

    const dots = [...container.querySelectorAll<HTMLElement>('ol > li span[aria-hidden].size-3')]
    expect(dots.map((dot) => dot.style.backgroundColor)).toEqual([
      '',
      'rgb(0, 0, 1)',
      'rgb(0, 0, 2)',
    ])
  })

  it('leaves out device health and shows an unknown ability by its raw name', () => {
    activeManifests.current = []
    withAbilities([
      { ability: 'battery', unit: 'volt', depthCm: 0 },
      { ability: 'probe_moisture', unit: 'percent', depthCm: 40 },
    ])

    render(<SensorMeasurementProfile sensor={sensor} />)

    const [, only, ...rest] = depthRows()
    expect(rest).toEqual([])
    expect(only).toHaveTextContent('40 cm')
    expect(within(only).getByText('probe_moisture')).toBeInTheDocument()
    expect(screen.queryByText('Batterie')).not.toBeInTheDocument()
  })

  it('renders nothing for a model without abilities', () => {
    withAbilities([])

    const { container } = render(<SensorMeasurementProfile sensor={sensor} />)

    expect(container).toBeEmptyDOMElement()
  })
})
