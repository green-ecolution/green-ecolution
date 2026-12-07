import { describe, it, expect } from 'vitest'
import { getI18n } from '../../lib/i18n/instance'
import type { PlanResponse } from '@green-ecolution/backend-client'
import { render, screen } from '../../testing/utils'
import { defineStopList } from './defineStopList'

const EMPTY = 'common:actions.save' as never
const plan = { id: 'p', stops: ['a', 'b'] } as unknown as PlanResponse

const make = (items: { id: string }[]) => {
  const stops = (ids: string[]) => items.filter((i) => ids.includes(i.id))
  return defineStopList({
    useStops: stops,
    getKey: (i) => i.id,
    Item: ({ item }) => <span>stop {item.id}</span>,
    emptyMessage: EMPTY,
  })
}

describe('defineStopList', () => {
  it('renders every stop through Item', () => {
    const StopList = make([{ id: 'a' }, { id: 'b' }, { id: 'c' }])
    render(<StopList plan={plan} />)
    expect(screen.getByText('stop a')).toBeInTheDocument()
    expect(screen.getByText('stop b')).toBeInTheDocument()
    expect(screen.queryByText('stop c')).not.toBeInTheDocument()
  })

  it('shows the empty message without stops', () => {
    const StopList = make([])
    render(<StopList plan={plan} />)
    expect(screen.getByText(getI18n().t(EMPTY))).toBeInTheDocument()
  })
})
