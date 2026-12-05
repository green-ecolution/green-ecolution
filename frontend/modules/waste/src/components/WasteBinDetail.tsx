import { useId, type ReactNode } from 'react'
import { Link } from '@tanstack/react-router'
import { format } from 'date-fns'
import { useTranslation } from 'react-i18next'
import { Card, CardContent, CardHeader, CardTitle, DetailedList } from '@green-ecolution/ui'
import EntityDetailPage from '@green-ecolution/module-kit/components/general/detail/EntityDetailPage'
import { queryRoots } from '@green-ecolution/module-kit/api/queries'
import { useDateLocale } from '@green-ecolution/module-kit/lib/i18n/useFormatters'
import { wasteBinApi, type WasteBin } from '../api/client'
import { wasteRoots } from '../api/roots'
import { binTarget } from '../lib/targets'
import FillStateBadge from './FillStateBadge'

interface WasteBinDetailProps {
  bin: WasteBin
}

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

const WasteBinDetail = ({ bin }: WasteBinDetailProps) => {
  const { t } = useTranslation('waste')
  const dateLocale = useDateLocale()
  const formatDateTime = (value: string) =>
    format(new Date(value), 'dd.MM.yyyy, HH:mm', { locale: dateLocale })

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
      label: t('detail.masterData.dataSourceLabel'),
      value: bin.provider ?? t('detail.masterData.manuallyCreated'),
    },
    {
      label: t('detail.masterData.lastUpdateLabel'),
      value: format(new Date(bin.updatedAt), 'dd.MM.yyyy', { locale: dateLocale }),
    },
  ]

  const fill = [
    {
      label: t('detail.fill.stateLabel'),
      value: <FillStateBadge state={bin.fillState} percent={bin.fillPercent} />,
    },
    {
      label: t('detail.fill.levelLabel'),
      value:
        bin.fillPercent != null
          ? t('units.percent', { value: bin.fillPercent })
          : t('detail.fill.noMeasurement'),
    },
    {
      label: t('detail.fill.lastMeasurementLabel'),
      value: bin.fillMeasuredAt
        ? formatDateTime(bin.fillMeasuredAt)
        : t('detail.fill.noMeasurement'),
    },
    {
      label: t('detail.fill.lastEmptiedLabel'),
      value: bin.lastEmptiedAt ? formatDateTime(bin.lastEmptiedAt) : t('detail.fill.neverEmptied'),
    },
    {
      label: t('detail.fill.sensorLabel'),
      value: bin.sensorId ? (
        <Link
          to="/sensors/$sensorId"
          params={{ sensorId: bin.sensorId }}
          className="break-all text-green-dark underline hover:text-green-light"
        >
          {bin.sensorId}
        </Link>
      ) : (
        t('detail.fill.noSensor')
      ),
    },
  ]

  return (
    <EntityDetailPage
      header={{
        backLink: { link: { to: '/waste-bins' }, label: t('detail.backToList') },
        title: <>{t('detail.title', { number: bin.number })}</>,
        badge: <FillStateBadge state={bin.fillState} percent={bin.fillPercent} size="lg" />,
      }}
      actions={{
        edit: {
          link: { to: '/waste-bins/$wasteBinId/edit', params: { wasteBinId: bin.id } },
          label: t('detail.editLink'),
          permission: 'waste_bin:update',
        },
        transfer: {
          permission: 'waste_bin:update',
          organizationId: bin.organizationId,
          run: (organizationId) =>
            wasteBinApi.transferWasteBin({
              wasteBinId: bin.id,
              transferRequest: { organizationId },
            }),
          // An attached sensor moves along with the bin.
          invalidates: [...wasteRoots.bin, ...queryRoots.sensor],
          texts: {
            dialogTitle: t('detail.transferDialogTitle', { number: bin.number }),
            dialogDescription: t('detail.transferDialogDescription'),
            success: t('detail.transferSuccessToast'),
            error: t('detail.transferErrorToast'),
          },
        },
        remove: {
          permission: 'waste_bin:delete',
          run: () => wasteBinApi.deleteWasteBin({ wasteBinId: bin.id }),
          leaveTo: { to: '/waste-bins', search: { page: 1 } },
          invalidates: wasteRoots.bin,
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
        <DetailCard title={t('detail.fill.title')}>
          <DetailedList details={fill} columns={1} />
        </DetailCard>
      </div>
    </EntityDetailPage>
  )
}

export default WasteBinDetail
