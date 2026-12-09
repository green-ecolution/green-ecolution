import { describe, expect, it } from 'vitest'
import { isRedirect } from '@tanstack/react-router'
import { Route } from './index'

describe('/irrigation', () => {
  it('lands on the cluster list', () => {
    const beforeLoad = Route.options.beforeLoad as () => unknown
    let thrown: unknown
    try {
      beforeLoad()
    } catch (error) {
      thrown = error
    }

    expect(isRedirect(thrown)).toBe(true)
    expect((thrown as { options: { to?: string } }).options.to).toBe('/irrigation/clusters')
  })
})
