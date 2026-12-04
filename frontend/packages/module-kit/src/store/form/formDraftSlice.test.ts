import { describe, it, expect, beforeEach } from 'vitest'
import { renderHook } from '@testing-library/react'
import { setOrganizationScope } from '../../lib/auth/scope/organizationScopeStore'
import { useFormDraft } from './useFormDraft'
import useFormDraftStore from './formDraftStore'
import type { FormDraftKey, FormDraftState } from './formDraftSlice'

interface TestClusterForm {
  name?: string
  address?: string
  treeIds?: number[]
}

interface TestTreeForm {
  latitude?: number
  longitude?: number
  plantingYear?: number
  species?: string
}

interface TestPlanForm {
  date?: string
  transporterId?: number
  stopIds?: number[]
}

const getDraft = <T>(key: FormDraftKey): FormDraftState<T> | undefined => {
  return useFormDraftStore.getState().formDrafts[key] as FormDraftState<T> | undefined
}

describe('formDraftSlice', () => {
  beforeEach(() => {
    useFormDraftStore.getState().clearAllFormDrafts()
  })

  describe('setFormDraft', () => {
    it('should store data with hasChanges=false', () => {
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'Test', treeIds: [] })

      const draft = useFormDraftStore.getState().formDrafts['cluster-create']
      expect(draft?.data).toEqual({ name: 'Test', treeIds: [] })
      expect(draft?.hasChanges).toBe(false)
    })

    it('should overwrite existing draft with hasChanges=false', () => {
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'First' })
      useFormDraftStore.getState().markFormDraftChanged('cluster-create')
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'Second' })

      const draft = useFormDraftStore.getState().formDrafts['cluster-create']
      expect(draft?.data).toEqual({ name: 'Second' })
      expect(draft?.hasChanges).toBe(false)
    })
  })

  describe('module-owned form types', () => {
    it('stores drafts under a key the core does not know', () => {
      useFormDraftStore.getState().setFormDraft('waste-bin-create', { label: 'Bin' })
      useFormDraftStore.getState().markFormDraftChanged('waste-bin-create')

      expect(getDraft<{ label: string }>('waste-bin-create')).toEqual({
        data: { label: 'Bin' },
        hasChanges: true,
        scope: null,
      })
    })
  })

  describe('updateFormDraft', () => {
    it('should update data and leave hasChanges to markFormDraftChanged', () => {
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'Test', treeIds: [] })
      useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-create', (prev) => ({
        ...prev,
        treeIds: [1, 2, 3],
      }))

      const draft = getDraft<TestClusterForm>('cluster-create')
      expect(draft?.data?.treeIds).toEqual([1, 2, 3])
      expect(draft?.hasChanges).toBe(false)
    })

    it('should keep an already changed draft marked as changed', () => {
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'Test', treeIds: [] })
      useFormDraftStore.getState().markFormDraftChanged('cluster-create')
      useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-create', (prev) => ({
        ...prev,
        treeIds: [1, 2, 3],
      }))

      expect(getDraft<TestClusterForm>('cluster-create')?.hasChanges).toBe(true)
    })

    it('should handle null prev value gracefully', () => {
      useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-create', (prev) => ({
        name: prev?.name ?? '',
        treeIds: [1, 2, 3],
      }))

      const draft = getDraft<TestClusterForm>('cluster-create')
      expect(draft?.data).toEqual({ name: '', treeIds: [1, 2, 3] })
      expect(draft?.hasChanges).toBe(false)
    })

    it('should preserve other fields when updating specific field', () => {
      useFormDraftStore.getState().setFormDraft('cluster-create', {
        name: 'Test Cluster',
        address: 'Test Address',
        treeIds: [],
      })

      useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-create', (prev) => ({
        ...prev,
        treeIds: [1, 2, 3],
      }))

      const draft = getDraft<TestClusterForm>('cluster-create')
      expect(draft?.data?.name).toBe('Test Cluster')
      expect(draft?.data?.address).toBe('Test Address')
      expect(draft?.data?.treeIds).toEqual([1, 2, 3])
    })
  })

  describe('markFormDraftChanged', () => {
    it('should set hasChanges=true without modifying data', () => {
      useFormDraftStore.getState().setFormDraft('tree-update', { latitude: 54.0, longitude: 9.0 })
      useFormDraftStore.getState().markFormDraftChanged('tree-update')

      const draft = getDraft<TestTreeForm>('tree-update')
      expect(draft?.hasChanges).toBe(true)
      expect(draft?.data?.latitude).toBe(54.0)
    })

    it('should create entry with hasChanges=true if not exists', () => {
      useFormDraftStore.getState().markFormDraftChanged('plan-create')

      expect(useFormDraftStore.getState().formDrafts['plan-create']?.hasChanges).toBe(true)
      expect(useFormDraftStore.getState().formDrafts['plan-create']?.data).toBeNull()
    })
  })

  describe('clearFormDraft', () => {
    it('should remove draft completely', () => {
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'Test' })
      useFormDraftStore.getState().clearFormDraft('cluster-create')

      expect(useFormDraftStore.getState().formDrafts['cluster-create']).toBeUndefined()
    })

    it('should not affect other drafts', () => {
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'Create' })
      useFormDraftStore.getState().setFormDraft('cluster-update', { name: 'Update' })
      useFormDraftStore.getState().clearFormDraft('cluster-create')

      expect(useFormDraftStore.getState().formDrafts['cluster-create']).toBeUndefined()
      expect(useFormDraftStore.getState().formDrafts['cluster-update']?.data).toEqual({
        name: 'Update',
      })
    })
  })

  describe('clearAllFormDrafts', () => {
    it('should remove all drafts', () => {
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'Cluster' })
      useFormDraftStore.getState().setFormDraft('tree-create', { species: 'Oak' })
      useFormDraftStore.getState().setFormDraft('plan-update', { date: '2024-01-01' })

      useFormDraftStore.getState().clearAllFormDrafts()

      expect(useFormDraftStore.getState().formDrafts).toEqual({})
    })
  })

  describe('isolation between keys', () => {
    it('should keep create and update drafts separate', () => {
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'New Cluster' })
      useFormDraftStore.getState().setFormDraft('cluster-update', { name: 'Existing Cluster' })

      expect(getDraft<TestClusterForm>('cluster-create')?.data?.name).toBe('New Cluster')
      expect(getDraft<TestClusterForm>('cluster-update')?.data?.name).toBe('Existing Cluster')
    })

    it('should keep different form types separate', () => {
      useFormDraftStore.getState().setFormDraft('tree-create', { species: 'Oak' })
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'Cluster' })
      useFormDraftStore.getState().setFormDraft('plan-create', { date: '2024-01-01' })

      expect(getDraft<TestTreeForm>('tree-create')?.data).toEqual({ species: 'Oak' })
      expect(getDraft<TestClusterForm>('cluster-create')?.data).toEqual({ name: 'Cluster' })
      expect(getDraft<TestPlanForm>('plan-create')?.data).toEqual({
        date: '2024-01-01',
      })
    })

    it('should allow hasChanges to differ between keys', () => {
      useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'Test' })
      useFormDraftStore.getState().setFormDraft('cluster-update', { name: 'Test' })
      useFormDraftStore.getState().markFormDraftChanged('cluster-create')

      expect(useFormDraftStore.getState().formDrafts['cluster-create']?.hasChanges).toBe(true)
      expect(useFormDraftStore.getState().formDrafts['cluster-update']?.hasChanges).toBe(false)
    })
  })
})

describe('Form → Map → Form roundtrip (Bug Prevention)', () => {
  beforeEach(() => {
    useFormDraftStore.getState().clearAllFormDrafts()
  })

  describe('Map saves when no prior draft exists (edit flow)', () => {
    it('should save treeIds when no prior draft exists', () => {
      expect(useFormDraftStore.getState().formDrafts['cluster-update']).toBeUndefined()

      useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-update', (prev) => ({
        ...(prev ?? {}),
        treeIds: [101, 102, 103],
      }))
      useFormDraftStore.getState().markFormDraftChanged('cluster-update')

      const draft = getDraft<TestClusterForm>('cluster-update')
      expect(draft?.data?.treeIds).toEqual([101, 102, 103])
      expect(draft?.hasChanges).toBe(true)
    })

    it('should save stopIds when no prior draft exists', () => {
      expect(useFormDraftStore.getState().formDrafts['plan-update']).toBeUndefined()

      useFormDraftStore.getState().updateFormDraft<TestPlanForm>('plan-update', (prev) => ({
        ...(prev ?? {}),
        stopIds: [10, 20, 30],
      }))

      const draft = getDraft<TestPlanForm>('plan-update')
      expect(draft?.data?.stopIds).toEqual([10, 20, 30])
    })

    it('should save coordinates when no prior draft exists', () => {
      expect(useFormDraftStore.getState().formDrafts['tree-update']).toBeUndefined()

      useFormDraftStore.getState().updateFormDraft<TestTreeForm>('tree-update', (prev) => ({
        ...(prev ?? {}),
        latitude: 54.123,
        longitude: 9.456,
      }))

      const draft = getDraft<TestTreeForm>('tree-update')
      expect(draft?.data?.latitude).toBe(54.123)
      expect(draft?.data?.longitude).toBe(9.456)
    })
  })

  describe('Form saves draft before map navigation', () => {
    it('should preserve all form fields after map updates only treeIds', () => {
      useFormDraftStore.getState().setFormDraft('cluster-update', {
        name: 'Existing Cluster',
        address: 'Existing Address',
        treeIds: [1, 2],
      })

      useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-update', (prev) => ({
        ...prev,
        treeIds: [1, 2, 3, 4, 5],
      }))

      const draft = getDraft<TestClusterForm>('cluster-update')
      expect(draft?.data?.name).toBe('Existing Cluster')
      expect(draft?.data?.address).toBe('Existing Address')
      expect(draft?.data?.treeIds).toEqual([1, 2, 3, 4, 5])
    })
  })

  it('TreeCluster: treeIds should be preserved after map selection', () => {
    useFormDraftStore.getState().setFormDraft('cluster-create', {
      name: 'Stadtpark Gruppe',
      address: 'Musterstraße 1',
      treeIds: [],
    })

    useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-create', (prev) => ({
      ...prev,
      treeIds: [101, 102, 103],
    }))
    useFormDraftStore.getState().markFormDraftChanged('cluster-create')

    const draft = getDraft<TestClusterForm>('cluster-create')

    expect(draft?.data?.treeIds).toEqual([101, 102, 103])
    expect(draft?.data?.name).toBe('Stadtpark Gruppe')
    expect(draft?.data?.address).toBe('Musterstraße 1')
    expect(draft?.hasChanges).toBe(true)
  })

  it('TreeCluster update: treeIds should be preserved after map selection', () => {
    useFormDraftStore.getState().setFormDraft('cluster-update', {
      name: 'Existing Cluster',
      address: 'Existing Address',
      treeIds: [1, 2],
    })

    useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-update', (prev) => ({
      ...prev,
      treeIds: [1, 2, 3, 4, 5],
    }))
    useFormDraftStore.getState().markFormDraftChanged('cluster-update')

    const draft = getDraft<TestClusterForm>('cluster-update')
    expect(draft?.data?.treeIds).toEqual([1, 2, 3, 4, 5])
    expect(draft?.hasChanges).toBe(true)
  })

  it('Plan: stopIds should be preserved after map selection', () => {
    useFormDraftStore.getState().setFormDraft('plan-create', {
      date: new Date().toISOString(),
      transporterId: 1,
      stopIds: [],
    })

    useFormDraftStore.getState().updateFormDraft<TestPlanForm>('plan-create', (prev) => ({
      ...prev,
      stopIds: [10, 20, 30],
    }))
    useFormDraftStore.getState().markFormDraftChanged('plan-create')

    const draft = getDraft<TestPlanForm>('plan-create')
    expect(draft?.data?.stopIds).toEqual([10, 20, 30])
    expect(draft?.data?.transporterId).toBe(1)
    expect(draft?.hasChanges).toBe(true)
  })

  it('Tree: coordinates should be preserved after map edit', () => {
    useFormDraftStore.getState().setFormDraft('tree-create', {
      latitude: 54.0,
      longitude: 9.0,
      plantingYear: 2024,
    })

    useFormDraftStore.getState().updateFormDraft<TestTreeForm>('tree-create', (prev) => ({
      ...prev,
      latitude: 54.123,
      longitude: 9.456,
    }))
    useFormDraftStore.getState().markFormDraftChanged('tree-create')

    const draft = getDraft<TestTreeForm>('tree-create')
    expect(draft?.data?.latitude).toBe(54.123)
    expect(draft?.data?.longitude).toBe(9.456)
    expect(draft?.data?.plantingYear).toBe(2024)
    expect(draft?.hasChanges).toBe(true)
  })

  it('Tree update: coordinates should be preserved after map edit', () => {
    useFormDraftStore.getState().setFormDraft('tree-update', {
      latitude: 54.0,
      longitude: 9.0,
      species: 'Eiche',
    })

    useFormDraftStore.getState().updateFormDraft<TestTreeForm>('tree-update', (prev) => ({
      ...prev,
      latitude: 54.789,
      longitude: 9.012,
    }))
    useFormDraftStore.getState().markFormDraftChanged('tree-update')

    const draft = getDraft<TestTreeForm>('tree-update')
    expect(draft?.data?.latitude).toBe(54.789)
    expect(draft?.data?.longitude).toBe(9.012)
    expect(draft?.data?.species).toBe('Eiche')
    expect(draft?.hasChanges).toBe(true)
  })

  it('Multiple navigations: data should persist through multiple map visits', () => {
    useFormDraftStore.getState().setFormDraft('cluster-create', {
      name: 'Test',
      treeIds: [],
    })

    useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-create', (prev) => ({
      ...prev,
      treeIds: [1, 2],
    }))

    useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-create', (prev) => ({
      ...prev,
      treeIds: [1, 2, 3, 4],
    }))

    useFormDraftStore.getState().updateFormDraft<TestClusterForm>('cluster-create', (prev) => ({
      ...prev,
      treeIds: [1, 3],
    }))

    const draft = getDraft<TestClusterForm>('cluster-create')
    expect(draft?.data?.treeIds).toEqual([1, 3])
    expect(draft?.data?.name).toBe('Test')
  })
})

describe('Type safety for FormDraftKey', () => {
  beforeEach(() => {
    useFormDraftStore.getState().clearAllFormDrafts()
  })

  it('should accept all valid FormDraftKey combinations', () => {
    const validKeys: FormDraftKey[] = [
      'tree-create',
      'tree-update',
      'cluster-create',
      'cluster-update',
      'plan-create',
      'plan-update',
      'vehicle-create',
      'vehicle-update',
    ]

    validKeys.forEach((key) => {
      useFormDraftStore.getState().setFormDraft(key, { test: true })
      expect(useFormDraftStore.getState().formDrafts[key]).toBeDefined()
    })
  })
})

describe('formDraftSlice organization scope', () => {
  beforeEach(() => {
    useFormDraftStore.getState().clearAllFormDrafts()
    setOrganizationScope('u1', null)
  })

  it('stamps a draft with the scope it was made under', () => {
    setOrganizationScope('u1', 'firma_a')
    useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'A' })

    expect(useFormDraftStore.getState().formDrafts['cluster-create']?.scope).toBe('firma_a')
  })

  it('does not restore a draft under another scope', () => {
    setOrganizationScope('u1', 'firma_a')
    useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'A' })
    useFormDraftStore.getState().markFormDraftChanged('cluster-create')

    setOrganizationScope('u1', 'firma_b')
    const { result } = renderHook(() => useFormDraft<{ name: string }>('cluster', 'create'))

    expect(result.current.data).toBeNull()
    expect(result.current.hasChanges).toBe(false)
  })

  it('starts fresh when updating a draft of another scope', () => {
    setOrganizationScope('u1', 'firma_a')
    useFormDraftStore.getState().setFormDraft('cluster-create', { name: 'A' })

    setOrganizationScope('u1', 'firma_b')
    useFormDraftStore
      .getState()
      .updateFormDraft<{ name?: string }>('cluster-create', (prev) => ({ ...prev, address: 'x' }))

    expect(useFormDraftStore.getState().formDrafts['cluster-create']?.data).toEqual({
      address: 'x',
    })
    expect(useFormDraftStore.getState().formDrafts['cluster-create']?.scope).toBe('firma_b')
  })
})
