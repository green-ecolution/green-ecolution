import { Suspense } from 'react'
import { useTranslation } from 'react-i18next'
import MapLegend from '@green-ecolution/module-kit/components/map-gl/MapLegend'
import {
  chooseColoringEntry,
  coloringLegend,
} from '@green-ecolution/module-kit/components/map-gl/objects/chosenColoring'
import { contributionsFor } from '@green-ecolution/module-kit/modules/objectContributions'
import type { I18nKey } from '@green-ecolution/module-kit/modules/types'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import useMapViewStore from '@green-ecolution/module-kit/store/mapViewStore'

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
  return (
    // Below lg the toolbars float over the map, stacked so no module covers another's;
    // only their controls take touches, so the gaps between them still pan the map.
    <div className="pointer-events-none absolute inset-x-0 top-0 z-20 flex flex-col [&_a,&_button,&_input,&_select,&_label,&_textarea,&_[role=button]]:pointer-events-auto lg:pointer-events-auto lg:static">
      {manifests.map(
        ({ key, map }) =>
          map?.Toolbar && (
            <Suspense key={key} fallback={null}>
              <map.Toolbar />
            </Suspense>
          ),
      )}
    </div>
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
  const choices = useMapViewStore((state) => state.coloringChoices)
  const activeKeys = new Set(manifests.map(({ key }) => key))
  const translate = (key: I18nKey) => i18n.t(key)
  const sections = manifests.flatMap(({ key, map, objects }) => {
    const contributed = (objects ?? []).flatMap(({ kind }) => {
      const entries = contributionsFor(manifests, activeKeys, { module: key, kind })
      const { chosen } = chooseColoringEntry(entries, choices[`${key}.${kind}`])
      const coloring = chosen?.contribution.coloring
      return coloring ? [coloringLegend(coloring, translate)] : []
    })
    if (contributed.length > 0) return contributed
    return map?.legend
      ? [
          {
            heading: translate(map.legend.headingKey),
            groups: map.legend.coloring.groups.map((group) =>
              group.map(({ labelKey, color }) => ({ label: translate(labelKey), color })),
            ),
          },
        ]
      : []
  })
  return <MapLegend sections={sections} />
}
