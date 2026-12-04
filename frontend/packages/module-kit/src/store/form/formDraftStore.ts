import { create } from 'zustand'
import { devtools } from 'zustand/middleware'
import { immer } from 'zustand/middleware/immer'
import { getOrganizationScope } from '../../lib/auth/scope/organizationScopeStore'
import type { FormDraftSlice } from './formDraftSlice'

const useFormDraftStore = create<FormDraftSlice>()(
  devtools(
    immer((set) => ({
      formDrafts: {},

      setFormDraft: (key, data) =>
        set((state) => {
          state.formDrafts[key] = { data, hasChanges: false, scope: getOrganizationScope() }
        }),

      // Writing data is not the same as changing it: whether the user actually
      // altered something is decided by the caller via markFormDraftChanged.
      updateFormDraft: (key, updater) =>
        set((state) => {
          const scope = getOrganizationScope()
          const draft = state.formDrafts[key]?.scope === scope ? state.formDrafts[key] : undefined
          const current = (draft?.data as Parameters<typeof updater>[0]) ?? null
          state.formDrafts[key] = {
            data: updater(current),
            hasChanges: draft?.hasChanges ?? false,
            scope,
          }
        }),

      markFormDraftChanged: (key) =>
        set((state) => {
          const scope = getOrganizationScope()
          if (state.formDrafts[key]?.scope === scope) {
            state.formDrafts[key].hasChanges = true
          } else {
            state.formDrafts[key] = { data: null, hasChanges: true, scope }
          }
        }),

      clearFormDraft: (key) =>
        set((state) => {
          delete state.formDrafts[key]
        }),

      clearAllFormDrafts: () =>
        set((state) => {
          state.formDrafts = {}
        }),
    })),
    { name: 'form-drafts' },
  ),
)

export default useFormDraftStore
