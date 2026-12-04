import { create, StateCreator } from 'zustand'
import { devtools, persist } from 'zustand/middleware'
import { immer } from 'zustand/middleware/immer'

interface SidebarSlice {
  sidebarCollapsed: boolean | null
  setSidebarCollapsed: (collapsed: boolean) => void
}

interface PwaSlice {
  pwaHintDismissedAt: number | null
  dismissPwaHint: () => void
}

type Store = SidebarSlice & PwaSlice
type Mutators = [
  ['zustand/devtools', never],
  ['zustand/persist', unknown],
  ['zustand/immer', never],
]

const createSidebarSlice: StateCreator<Store, Mutators, [], SidebarSlice> = (set) => ({
  sidebarCollapsed: null,
  setSidebarCollapsed: (collapsed) =>
    set((state) => {
      state.sidebarCollapsed = collapsed
    }),
})

const createPwaSlice: StateCreator<Store, Mutators, [], PwaSlice> = (set) => ({
  pwaHintDismissedAt: null,
  dismissPwaHint: () =>
    set((state) => {
      state.pwaHintDismissedAt = Date.now()
    }),
})

export const STORE_PERSIST_KEY = 'green-ecolution-preferences'

const useStore = create<Store>()(
  devtools(
    persist(
      immer((...a) => ({
        ...createSidebarSlice(...a),
        ...createPwaSlice(...a),
      })),
      {
        name: STORE_PERSIST_KEY,
        partialize: (s) => ({
          sidebarCollapsed: s.sidebarCollapsed,
          pwaHintDismissedAt: s.pwaHintDismissedAt,
        }),
      },
    ),
  ),
)

export default useStore
