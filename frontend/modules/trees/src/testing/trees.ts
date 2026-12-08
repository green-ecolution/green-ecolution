import { http, HttpResponse } from 'msw'
import type { TreeMarkerResponse, TreeResponse } from '@green-ecolution/backend-client'
import { API_BASE, wirePage } from '@green-ecolution/module-kit/testing/api'

const baseUrl = `${API_BASE}/v1`

export const TREE_FIRST_ID = '0190a8e9-7c4f-7000-8000-00000000a001'
export const TREE_SECOND_ID = '0190a8e9-7c4f-7000-8000-00000000a002'

// Wire format: the generated client maps these snake_case keys to camelCase.
export const wireTree = (tree: TreeResponse) => ({
  id: tree.id,
  number: tree.number,
  species: tree.species,
  planting_year: tree.plantingYear,
  description: tree.description,
  latitude: tree.latitude,
  longitude: tree.longitude,
  organization_id: tree.organizationId,
  provider: tree.provider ?? null,
  sensor: null,
  created_at: tree.createdAt,
  updated_at: tree.updatedAt,
})

const wireMarker = (tree: TreeMarkerResponse) => ({
  id: tree.id,
  number: tree.number,
  latitude: tree.latitude,
  longitude: tree.longitude,
  has_sensor: tree.hasSensor,
  organization_id: tree.organizationId,
})

export const treeFixtures: TreeResponse[] = [
  {
    id: TREE_FIRST_ID,
    number: 'T-0042',
    species: 'Quercus robur',
    plantingYear: 2012,
    description: '',
    latitude: 54.7836,
    longitude: 9.4321,
    organizationId: 'org-1',
    createdAt: '2026-10-01T00:00:00Z',
    updatedAt: '2026-10-27T08:30:00Z',
  },
  {
    id: TREE_SECOND_ID,
    number: 'T-0043',
    species: 'Tilia cordata',
    plantingYear: 2019,
    description: '',
    latitude: 54.7801,
    longitude: 9.4402,
    organizationId: 'org-1',
    createdAt: '2026-10-02T00:00:00Z',
    updatedAt: '2026-10-27T07:00:00Z',
  },
]

export const markerFixtures: TreeMarkerResponse[] = treeFixtures.map((tree) => ({
  id: tree.id,
  number: tree.number,
  latitude: tree.latitude,
  longitude: tree.longitude,
  hasSensor: false,
  organizationId: tree.organizationId,
}))

const page = (trees: TreeResponse[]) =>
  wirePage(trees.map(wireTree), { totalUnfiltered: treeFixtures.length })

/** The parameters of every list request, for tests of contributed filters and sorts. */
export const listRequests: URLSearchParams[] = []

/** The parameters of every markers request. */
export const markerRequests: URLSearchParams[] = []

export const treeHandlers = [
  http.get(`${baseUrl}/trees/markers`, ({ request }) => {
    markerRequests.push(new URL(request.url).searchParams)
    return HttpResponse.json({ data: markerFixtures.map(wireMarker) })
  }),

  http.get(`${baseUrl}/trees/planting-years`, () =>
    HttpResponse.json([...new Set(treeFixtures.map((tree) => tree.plantingYear))]),
  ),

  http.get(`${baseUrl}/trees`, ({ request }) => {
    const url = new URL(request.url)
    listRequests.push(url.searchParams)
    const q = url.searchParams.get('q')?.toLowerCase()
    const trees = treeFixtures.filter(
      (tree) =>
        !q || tree.number.toLowerCase().includes(q) || tree.species.toLowerCase().includes(q),
    )
    return HttpResponse.json(page(trees))
  }),

  http.get(`${baseUrl}/trees/:id`, ({ params }) => {
    const tree = treeFixtures.find((candidate) => candidate.id === params.id)
    return tree
      ? HttpResponse.json(wireTree(tree))
      : HttpResponse.json({ error: 'not found' }, { status: 404 })
  }),
]
