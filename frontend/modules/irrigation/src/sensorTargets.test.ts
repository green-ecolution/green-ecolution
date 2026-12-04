import { QueryClient } from '@tanstack/react-query'
import { SensorStatus } from '@green-ecolution/backend-client'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { queryRoots } from '@green-ecolution/module-kit/api/queries'
import { mapActivateError, mapReassignError } from '@green-ecolution/module-kit/api/sensorErrors'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import { legacyPreparedRedirect } from '@green-ecolution/module-kit/components/sensor/list/sensorListView'
import { irrigationRoots } from './api/roots'
import { irrigationManifest } from './manifest'
import { treeSensorTarget } from './sensorTargets'

const { listClusterSensorIds } = vi.hoisted(() => ({ listClusterSensorIds: vi.fn() }))

vi.mock('./api/client', async (importOriginal) => ({
  ...(await importOriginal<typeof import('./api/client')>()),
  clusterApi: { listClusterSensorIds },
}))

describe('treeSensorTarget', () => {
  beforeEach(() => {
    listClusterSensorIds.mockReset()
  })

  it('is the irrigation module’s only sensor target', () => {
    expect(irrigationManifest.targets).toEqual([treeSensorTarget])
    expect(treeSensorTarget.kind).toBe('tree')
    expect(treeSensorTarget.invalidate).toEqual(irrigationRoots.tree)
  })

  it('offers its sensor insights for every sensor, not only through the tree target', () => {
    expect(irrigationManifest.sensorInsights).toBeDefined()
  })

  it('drops the cluster filter when an old link moves to the prepared view', () => {
    expect(
      legacyPreparedRedirect({
        page: 2,
        statuses: [SensorStatus.Prepared],
        clusterIds: ['cluster-1'],
      }),
    ).toMatchObject({ page: 1, view: 'prepared', clusterIds: undefined })
  })

  it('keeps the cluster filter on the search param existing links use', () => {
    expect(treeSensorTarget.listFilter?.param).toBe('clusterIds')
  })

  it('resolves the cluster filter to the union of the clusters’ sensors', async () => {
    listClusterSensorIds.mockImplementation(({ clusterId }: { clusterId: string }) =>
      Promise.resolve(clusterId === 'c1' ? ['s1', 's2'] : ['s2', 's3']),
    )
    const options = treeSensorTarget.listFilter!.sensorIds(['c2', 'c1'])

    const ids = await new QueryClient().fetchQuery(options)

    expect(ids.sort()).toEqual(['s1', 's2', 's3'])
  })

  it('sits under the sensor root, so a sensor change refreshes the filter', () => {
    const { queryKey } = treeSensorTarget.listFilter!.sensorIds(['c1'])
    expect(queryRoots.sensor.some((root) => root[0] === queryKey[0])).toBe(true)
  })
})

describe('tree target wording in the core sensor flows', () => {
  const responseError = (status: number) => new Response(null, { status })

  it('words the sensor actions for a tree', () => {
    const t = getI18n().t
    const texts = treeSensorTarget.texts!
    expect(t(texts.reassignAction!)).toBe('Anderen Baum zuweisen')
    expect(t(texts.removeLinkAction!)).toBe('Baumverknüpfung aufheben')
  })

  it('words the link conflicts for a tree', () => {
    expect(mapActivateError(responseError(409), treeSensorTarget)).toBe(
      'Sensor ist bereits einem Baum zugeordnet.',
    )
    expect(mapReassignError(responseError(409), treeSensorTarget)).toBe(
      'Der Baum ist bereits einem anderen Sensor zugeordnet.',
    )
    expect(mapReassignError(new Error('boom'), treeSensorTarget)).toBe(
      'Baumwechsel fehlgeschlagen. Bitte erneut versuchen.',
    )
  })
})
