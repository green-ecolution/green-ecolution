import { Suspense } from 'react'
import { useTranslation } from 'react-i18next'
import MapLegend from '@green-ecolution/module-kit/components/map-gl/MapLegend'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'

export const MapOverviews = () => {
  const { manifests } = useActiveModules()
  return (
    <>
      {manifests.map(({ key, map }) => map && <map.Overview key={key} />)}
      <MapLegends />
    </>
  )
}

// Module slots may be lazy; outside the map's own Suspense they must not blank the page.
export const MapToolbars = () => {
  const { manifests } = useActiveModules()
  return manifests.map(
    ({ key, map }) =>
      map?.Toolbar && (
        <Suspense key={key} fallback={null}>
          <map.Toolbar />
        </Suspense>
      ),
  )
}

export const MapOverlays = () => {
  const { manifests } = useActiveModules()
  return manifests.map(
    ({ key, map }) =>
      map?.Overlay && (
        <Suspense key={key} fallback={null}>
          <map.Overlay />
        </Suspense>
      ),
  )
}

export const MapLegends = () => {
  const { i18n } = useTranslation()
  const { manifests } = useActiveModules()
  const sections = manifests.flatMap(({ map }) =>
    map?.legend
      ? [
          {
            heading: i18n.t(map.legend.headingKey),
            groups: map.legend.coloring.groups.map((group) =>
              group.map(({ labelKey, color }) => ({ label: i18n.t(labelKey), color })),
            ),
          },
        ]
      : [],
  )
  return <MapLegend sections={sections} />
}
