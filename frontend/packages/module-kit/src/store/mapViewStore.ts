import { create } from 'zustand'
import { devtools } from 'zustand/middleware'
import { immer } from 'zustand/middleware/immer'

// Live map viewport, mirrored from MapLibre on every move/zoom end. On /map the
// URL search params are the deep-link source of truth (synced debounced in
// useMapStoreSync); embedded maps elsewhere read this as their initial position.
//
// `null` means no position has been established yet — neither a deep link nor a
// move by the user. Readers fall back to the organization's configured centre
// then, which is why this is not seeded with a hardcoded default.
interface MapViewState {
  mapCenter: [number, number] | null
  mapZoom: number | null
  setMapCenter: (center: [number, number]) => void
  setMapZoom: (zoom: number) => void
  /** The task whose states color an object kind's points, keyed `<module>.<kind>`. */
  coloringChoices: Record<string, string>
  setColoringChoice: (object: string, taskKey: string) => void
}

const useMapViewStore = create<MapViewState>()(
  devtools(
    immer((set) => ({
      mapCenter: null,
      mapZoom: null,
      setMapCenter: (center) =>
        set((state) => {
          state.mapCenter = center
        }),
      setMapZoom: (zoom) =>
        set((state) => {
          state.mapZoom = zoom
        }),
      coloringChoices: {},
      setColoringChoice: (object, taskKey) =>
        set((state) => {
          state.coloringChoices[object] = taskKey
        }),
    })),
    { name: 'map-view' },
  ),
)

export default useMapViewStore
