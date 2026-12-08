import { useId, type ReactNode } from 'react'
import { Link } from '@tanstack/react-router'
import { format } from 'date-fns'
import { useTranslation } from 'react-i18next'
import { Card, CardContent, CardHeader, CardTitle, DetailedList } from '@green-ecolution/ui'
import EntityDetailPage from '@green-ecolution/module-kit/components/general/detail/EntityDetailPage'
import ContributedBadges from '@green-ecolution/module-kit/components/general/objects/ContributedBadges'
import ContributedDetailSections from '@green-ecolution/module-kit/components/general/objects/ContributedDetailSections'
import { useContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { queryRoots } from '@green-ecolution/module-kit/api/queries'
import { useDateLocale } from '@green-ecolution/module-kit/lib/i18n/useFormatters'
import { binApi, type Bin } from '../api/client'
import { binRoots } from '../api/roots'
import { BIN_KIND, BINS, binTarget } from '../lib/targets'

interface BinDetailProps {
  bin: Bin
}

const object = { module: BINS, kind: BIN_KIND }

const DetailCard = ({ title, children }: { title: string; children: ReactNode }) => {
  const headingId = useId()
  return (
    <section aria-labelledby={headingId}>
      <Card variant="outlined" className="h-full">
        <CardHeader>
          <CardTitle asChild>
            <h2 id={headingId}>{title}</h2>
          </CardTitle>
        </CardHeader>
        <CardContent>{children}</CardContent>
      </Card>
    </section>
  )
}

const BinDetail = ({ bin }: BinDetailProps) => {
  const { t } = useTranslation('bins')
  const dateLocale = useDateLocale()
  const states = useContributedStates(object, [bin.id])

  const masterData = [
    { label: t('detail.masterData.numberLabel'), value: bin.number },
    {
      label: t('detail.masterData.volumeLabel'),
      value: t('units.liters', { value: bin.volumeLiters }),
    },
    {
      label: t('detail.masterData.depthLabel'),
      value: t('units.centimeters', { value: bin.depthCm }),
    },
    {
      label: t('detail.masterData.coordinatesLabel'),
      value: `${bin.latitude.toFixed(6)}, ${bin.longitude.toFixed(6)}`,
    },
    {
      label: t('detail.masterData.sensorLabel'),
      value: bin.sensorId ? (
        <Link
          to="/sensors/$sensorId"
          params={{ sensorId: bin.sensorId }}
          className="break-all text-green-dark underline hover:text-green-light"
        >
          {bin.sensorId}
        </Link>
      ) : (
        t('detail.masterData.noSensor')
      ),
    },
    {
      label: t('detail.masterData.dataSourceLabel'),
      value: bin.provider ?? t('detail.masterData.manuallyCreated'),
    },
    {
      label: t('detail.masterData.lastUpdateLabel'),
      value: format(new Date(bin.updatedAt), 'dd.MM.yyyy', { locale: dateLocale }),
    },
  ]

  return (
    <EntityDetailPage
      header={{
        backLink: { link: { to: '/bins' }, label: t('detail.backToList') },
        title: <>{t('detail.title', { number: bin.number })}</>,
        badge: <ContributedBadges object={object} states={states} id={bin.id} />,
      }}
      actions={{
        edit: {
          link: { to: '/bins/$binId/edit', params: { binId: bin.id } },
          label: t('detail.editLink'),
          permission: 'waste_bin:update',
        },
        transfer: {
          permission: 'waste_bin:update',
          organizationId: bin.organizationId,
          run: (organizationId) =>
            binApi.transferBin({
              binId: bin.id,
              transferRequest: { organizationId },
            }),
          // An attached sensor moves along with the bin.
          invalidates: [...binRoots.bin, ...queryRoots.sensor],
          texts: {
            dialogTitle: t('detail.transferDialogTitle', { number: bin.number }),
            dialogDescription: t('detail.transferDialogDescription'),
            success: t('detail.transferSuccessToast'),
            error: t('detail.transferErrorToast'),
          },
        },
        remove: {
          permission: 'waste_bin:delete',
          run: () => binApi.deleteBin({ binId: bin.id }),
          leaveTo: { to: '/bins', search: { page: 1 } },
          invalidates: binRoots.bin,
          texts: {
            menuItem: t('detail.deleteMenuItem'),
            dialogTitle: t('detail.deleteDialogTitle', { number: bin.number }),
            dialogDescription: t('detail.deleteDialogDescription'),
            success: t('detail.deleteSuccessToast'),
            error: t('detail.deleteErrorToast'),
          },
        },
      }}
      comments={binTarget(bin.id)}
    >
      <div className="mt-10 grid gap-6 lg:grid-cols-2">
        <DetailCard title={t('detail.masterData.title')}>
          <DetailedList details={masterData} columns={1} />
        </DetailCard>
        <ContributedDetailSections object={object} id={bin.id} />
      </div>
    </EntityDetailPage>
  )
}

export default BinDetail
