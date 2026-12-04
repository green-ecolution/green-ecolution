import { useCallback, useState } from 'react'
import { Link, useNavigate } from '@tanstack/react-router'
import { Plus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { WateringStatus } from '@green-ecolution/backend-client'
import { Button } from '@green-ecolution/ui'
import Dialog from '../general/filter/Dialog'
import StatusFieldset from '../general/filter/fieldsets/StatusFieldset'
import { useIrrigationMapSearch } from '../../lib/mapSearch'
import MapFilterToolbar from './MapFilterToolbar'
import MapButtons from './MapButtons'
import { Can } from '@green-ecolution/module-kit/lib/auth/Can'

const MapToolbarBar = () => {
  const { t } = useTranslation('irrigation', { keyPrefix: 'map' })
  const navigate = useNavigate()
  const search = useIrrigationMapSearch()
  // Local input state so typing stays responsive; router navigations are
  // transitions and would lag a purely URL-controlled input.
  const [searchTerm, setSearchTerm] = useState(search.q ?? '')

  const handleSearchTermChange = useCallback(
    (value: string) => {
      setSearchTerm(value)
      navigate({
        to: '/map',
        search: (prev) => ({ ...prev, q: value || undefined }),
        replace: true,
      }).catch((error) => console.error('Navigation failed:', error))
    },
    [navigate],
  )

  const handleToggleStatus = useCallback(
    (status: WateringStatus) => {
      const current = search.wateringStatuses ?? []
      const next = current.includes(status)
        ? current.filter((s) => s !== status)
        : [...current, status]
      navigate({
        to: '/map',
        search: (prev) => ({ ...prev, wateringStatuses: next.length ? next : undefined }),
      }).catch((error) => console.error('Navigation failed:', error))
    },
    [navigate, search.wateringStatuses],
  )

  return (
    // Below lg the toolbar floats over the map; only its controls take touches,
    // so the gaps between them still pan the map.
    <div className="pointer-events-none absolute inset-x-0 top-0 z-20 flex items-center gap-2 p-3 [&_a,&_button,&_input]:pointer-events-auto lg:pointer-events-auto lg:static lg:shrink-0 lg:border-b lg:border-dark-100 lg:bg-[#FCFCFC] lg:px-4 lg:py-3">
      <MapFilterToolbar
        searchTerm={searchTerm}
        onSearchTermChange={handleSearchTermChange}
        statuses={search.wateringStatuses ?? []}
        onToggleStatus={handleToggleStatus}
        filterSlot={
          <Dialog headline={t('toolbar.filterDialogHeadline')} isOnMap fullUrlPath="/map">
            <StatusFieldset />
          </Dialog>
        }
        createSlot={
          <div className="flex items-center gap-2 lg:ml-auto">
            <MapButtons />
            <Can permission={['tree_cluster:create']}>
              <Button asChild>
                <Link to="/map/treecluster/new" search={(prev) => prev}>
                  <span className="hidden sm:inline">{t('toolbar.createGroup')}</span>
                  <Plus />
                </Link>
              </Button>
            </Can>
          </div>
        }
      />
    </div>
  )
}

export default MapToolbarBar
