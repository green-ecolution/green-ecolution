import { describe, expect, it, vi } from 'vitest'
import { detailQuery, fetchAllPages, fetchByIds, inIdOrder, listQuery } from './entityQueries'

const UUID = '0190a3b4-7c5d-7e8f-9a0b-1c2d3e4f5a6b'

describe('listQuery', () => {
  it('keys by the params', () => {
    const list = listQuery(['waste-bins', 'list'], vi.fn())
    expect(list({ page: 2 }).queryKey).toEqual(['waste-bins', 'list', { page: 2 }])
    expect(list().queryKey).toEqual(['waste-bins', 'list', {}])
  })
})

describe('detailQuery', () => {
  it('is enabled only for a uuid', () => {
    const detail = detailQuery(['vehicle'], vi.fn())
    expect(detail('not-a-uuid').enabled).toBe(false)
    expect(detail(UUID).enabled).toBe(true)
    expect(detail(UUID).queryKey).toEqual(['vehicle', UUID])
  })
})

describe('fetchAllPages', () => {
  it('fetches every page and concatenates in page order', async () => {
    const fetchPage = vi.fn((page: number) =>
      Promise.resolve({ data: [page], pagination: { totalPages: 3 } }),
    )
    expect(await fetchAllPages(fetchPage)).toEqual([1, 2, 3])
    expect(fetchPage.mock.calls).toEqual([
      [1, 100],
      [2, 100],
      [3, 100],
    ])
  })

  it('fetches once when there are no pages', async () => {
    const fetchPage = vi.fn(() => Promise.resolve({ data: ['a'], pagination: { totalPages: 0 } }))
    expect(await fetchAllPages(fetchPage)).toEqual(['a'])
    expect(fetchPage).toHaveBeenCalledTimes(1)
  })
})

describe('fetchByIds', () => {
  it('dedupes, chunks and keeps the order of the ids', async () => {
    const fetchChunk = vi.fn((ids: string[]) =>
      Promise.resolve(ids.filter((id) => id !== 'x').map((id) => ({ id }))),
    )
    const result = await fetchByIds(['b', 'a', 'b', 'x'], fetchChunk, (item) => item.id, 1)
    expect(fetchChunk.mock.calls).toEqual([[['b']], [['a']], [['x']]])
    expect(result).toEqual([{ id: 'b' }, { id: 'a' }, { id: 'b' }])
  })
})

describe('fetchByIds with a non-positive chunk', () => {
  it('still terminates and returns every id in order', async () => {
    const fetchChunk = vi.fn((ids: string[]) => Promise.resolve(ids.map((id) => ({ id }))))
    const result = await fetchByIds(['b', 'a'], fetchChunk, (item) => item.id, 0)
    expect(result).toEqual([{ id: 'b' }, { id: 'a' }])
  })
})

describe('inIdOrder', () => {
  it('orders by ids and drops unknown ones', () => {
    const items = [{ id: 'a' }, { id: 'b' }]
    expect(inIdOrder(items, ['b', 'z', 'a'], (item) => item.id)).toEqual([{ id: 'b' }, { id: 'a' }])
  })
})
