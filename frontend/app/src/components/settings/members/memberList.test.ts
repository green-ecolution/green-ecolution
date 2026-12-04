import { describe, it, expect, beforeAll } from 'vitest'
import type { TFunction } from 'i18next'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import type {
  OrganizationResponse,
  RoleResponse,
  UserResponse,
} from '@green-ecolution/module-kit/api/backendApi'
import {
  emptyMessageOf,
  fullNameOf,
  isFiltered,
  memberCountLabel,
  roleFilterOptions,
  sinceLabel,
} from './memberList'

let t: TFunction<'settings'>
beforeAll(() => {
  t = getI18n().getFixedT('de', 'settings')
})

const user = (firstName: string, lastName: string): UserResponse =>
  ({ firstName, lastName }) as UserResponse

describe('fullNameOf', () => {
  it('joins first and last name', () => {
    expect(fullNameOf(user('Anna', 'Ahlmann'))).toBe('Anna Ahlmann')
  })

  it('does not leave a stray space when a part is missing', () => {
    expect(fullNameOf(user('Anna', ''))).toBe('Anna')
  })
})

describe('memberCountLabel', () => {
  it('names one number without a filter', () => {
    expect(memberCountLabel(3, 3, false, t)).toBe('3 Personen')
  })

  it('uses the singular for one person', () => {
    expect(memberCountLabel(1, 1, false, t)).toBe('1 Person')
  })

  it('names both numbers with an active filter, so the narrowing stays visible', () => {
    expect(memberCountLabel(2, 7, true, t)).toBe('2 von 7 Personen')
  })
})

describe('emptyMessageOf', () => {
  it('says "no search hits" when filtered', () => {
    expect(emptyMessageOf(true, t)).toBe('Keine Person passt zu Suche und Filter.')
  })

  it('says "no members yet" when not filtered', () => {
    expect(emptyMessageOf(false, t)).toBe('Es sind noch keine Mitarbeitenden hinterlegt.')
  })
})

describe('isFiltered', () => {
  it('ignores a blank search', () => {
    expect(isFiltered('   ', null)).toBe(false)
  })

  it('counts a search or a role as a filter, never the organization', () => {
    expect(isFiltered('', null)).toBe(false)
    expect(isFiltered('nis', null)).toBe(true)
    expect(isFiltered('', 'r-lead')).toBe(true)
  })
})

describe('sinceLabel', () => {
  it('formats an ISO timestamp as MM/YYYY', () => {
    expect(sinceLabel('2026-08-17T14:30:00.000Z')).toBe('08/2026')
  })

  it('returns null for a missing value', () => {
    expect(sinceLabel(null)).toBe(null)
    expect(sinceLabel(undefined)).toBe(null)
  })

  it('returns null for an unparseable value', () => {
    expect(sinceLabel('not a date')).toBe(null)
  })
})

describe('roleFilterOptions', () => {
  const org = (id: string, name: string): OrganizationResponse =>
    ({ id, name }) as OrganizationResponse
  const role = (id: string, name: string, organizationId: string | null): RoleResponse =>
    ({ id, name, organizationId }) as RoleResponse

  const orgs = [org('amt', 'Grünflächenamt'), org('nord', 'Stadtgärtnerei Nord')]

  it('keeps same-named roles apart by grouping them under their organization', () => {
    const options = roleFilterOptions(
      [role('r1', 'Administrator', 'amt'), role('r2', 'Administrator', 'nord')],
      orgs,
      t,
    )

    expect(options).toEqual([
      { value: 'r1', label: 'Administrator', group: 'Grünflächenamt' },
      { value: 'r2', label: 'Administrator', group: 'Stadtgärtnerei Nord' },
    ])
  })

  it('emits groups in the order the organizations were given', () => {
    const options = roleFilterOptions(
      [role('r2', 'Gärtner', 'nord'), role('r1', 'Gärtner', 'amt')],
      orgs,
      t,
    )

    expect(options.map((option) => option.group)).toEqual(['Grünflächenamt', 'Stadtgärtnerei Nord'])
  })

  it('still lists a role whose organization is not visible instead of dropping it', () => {
    const options = roleFilterOptions([role('r9', 'Fremd', 'unbekannt')], orgs, t)

    expect(options).toEqual([{ value: 'r9', label: 'Fremd', group: 'Ohne Organisation' }])
  })

  it('yields nothing when there are no roles', () => {
    expect(roleFilterOptions([], orgs, t)).toEqual([])
  })
})
