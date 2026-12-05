import { Suspense } from 'react'
import { Link2 } from 'lucide-react'
import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { DataHealth, ListSensorsSortEnum } from '@green-ecolution/backend-client'
import ListSortMenu from '@green-ecolution/module-kit/components/general/list/ListSortMenu'
import type { ListFilterSpec } from '@green-ecolution/module-kit/components/general/list/listFilters'
import type { FilterChipDescriptor } from '@green-ecolution/module-kit/components/general/list/ActiveFilterChips'
import { sensorQueries } from '@green-ecolution/module-kit/api/queries'
import { listFilterValue, sensorListFiltersOf } from '@green-ecolution/module-kit/lib/targets'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { useSensorStatusDetails } from '@green-ecolution/module-kit/hooks/details/useDetailsForSensorStatus'
import { useDataQualityDetails } from '@green-ecolution/module-kit/hooks/details/useDetailsForDataHealth'
import { ACTIVATED_STATUSES } from '@green-ecolution/module-kit/components/sensor/list/sensorListView'
import { useSensorListSearch } from './useSensorListSearch'

export const useSensorListFilters = () => {
  const { t } = useTranslation('sensor')
  const { search, setSort, setFilter, setAttached } = useSensorListSearch()
  const getSensorStatusDetails = useSensorStatusDetails()
  const getDataQualityDetails = useDataQualityDetails()
  const { manifests } = useActiveModules()
  const { data: models } = useQuery(sensorQueries.models())

  const isPreparedView = search.view === 'prepared'
  const dataHealthLabel = (dataHealth: DataHealth) =>
    getDataQualityDetails({ dataHealth, implausibleRecent: 0 }).label

  const modelFilter: ListFilterSpec = {
    id: 'model',
    label: t('list.filterModel'),
    options: (models ?? []).map((model) => ({ value: model.id, label: model.name })),
    value: search.modelIds ?? [],
    onChange: (values) => setFilter('modelIds', values),
    chipLabel: (id) => models?.find((model) => model.id === id)?.name ?? t('card.modelUnknown'),
  }

  const activatedFilters: ListFilterSpec[] = [
    {
      id: 'status',
      label: t('list.filterStatus'),
      options: ACTIVATED_STATUSES.map((status) => ({
        value: status,
        label: getSensorStatusDetails(status).label,
      })),
      value: search.statuses ?? [],
      onChange: (values) => setFilter('statuses', values),
    },
    modelFilter,
    {
      id: 'data-health',
      label: t('list.filterDataHealth'),
      options: Object.values(DataHealth).map((health) => ({
        value: health,
        label: dataHealthLabel(health),
      })),
      value: search.dataHealth ?? [],
      onChange: (values) => setFilter('dataHealth', values),
    },
    {
      id: 'attached',
      label: t('list.filterAttached'),
      mode: 'single',
      icon: Link2,
      options: [
        { value: 'true', label: t('list.attachedOptionWith') },
        { value: 'false', label: t('list.attachedOptionWithout') },
      ],
      value: search.attached === undefined ? [] : [String(search.attached)],
      onChange: (values) => setAttached(values[0] === undefined ? undefined : values[0] === 'true'),
    },
  ]
  const filters = isPreparedView ? [modelFilter] : activatedFilters

  // The prepared view hides these dropdowns, but a shared URL can still set
  // them and the list applies them, so their chips must stay visible.
  const statuses = search.statuses ?? []
  const dataHealth = search.dataHealth ?? []
  const extraChips: FilterChipDescriptor[] = isPreparedView
    ? [
        ...statuses.map((status) => ({
          id: `status-${status}`,
          label: getSensorStatusDetails(status).label,
          onRemove: () =>
            setFilter(
              'statuses',
              statuses.filter((value) => value !== status),
            ),
        })),
        ...dataHealth.map((health) => ({
          id: `data-health-${health}`,
          label: dataHealthLabel(health),
          onRemove: () =>
            setFilter(
              'dataHealth',
              dataHealth.filter((value) => value !== health),
            ),
        })),
        ...(search.attached === undefined
          ? []
          : [
              {
                id: 'attached',
                label: search.attached
                  ? t('list.attachedOptionWith')
                  : t('list.attachedOptionWithout'),
                onRemove: () => setAttached(undefined),
              },
            ]),
      ]
    : []

  const customFilters = isPreparedView
    ? []
    : sensorListFiltersOf(manifests).map(({ module, kind, filter: { param, Control, Chips } }) => {
        const value = listFilterValue(search, param)
        const onChange = (values: string[]) => setFilter(param, values)
        return {
          id: `${module}:${kind}`,
          control: (
            <Suspense fallback={null}>
              <Control value={value} onChange={onChange} />
            </Suspense>
          ),
          chips: (
            <Suspense fallback={null}>
              <Chips value={value} onChange={onChange} />
            </Suspense>
          ),
          active: value.length > 0,
        }
      })

  // sort=status is deliberately not offered: the backend ranks activated-but-
  // never-reported sensors first, which does not match the displayed status
  // (derived from reading recency), so the visible order would mislead.
  const sortOptions: { value: ListSensorsSortEnum; label: string }[] = [
    { value: ListSensorsSortEnum.Id, label: t('list.sortId') },
    { value: ListSensorsSortEnum.LastReading, label: t('list.sortLastReading') },
    { value: ListSensorsSortEnum.CreatedAt, label: t('list.sortCreatedAt') },
  ]

  const sort = (
    <ListSortMenu
      options={sortOptions}
      field={search.sort ?? ListSensorsSortEnum.Id}
      direction={search.order ?? 'asc'}
      onChange={setSort}
    />
  )

  return { filters, extraChips, customFilters, sort }
}
