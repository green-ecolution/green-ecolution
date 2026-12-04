import {
  Alert,
  AlertDescription,
  Badge,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  DetailedList,
} from '@green-ecolution/ui'
import { irrigationPlantingYearIsFuture } from '@green-ecolution/domain-wasm'
import { format } from 'date-fns'
import { useTranslation } from 'react-i18next'
import { useDateLocale } from '@green-ecolution/module-kit/lib/i18n/useFormatters'
import type { Tree } from '../../api/client'

interface TreeMasterDataCardProps {
  tree: Tree
}

const TreeMasterDataCard = ({ tree }: TreeMasterDataCardProps) => {
  const { t } = useTranslation(['tree', 'common'])
  const dateLocale = useDateLocale()
  const noData = t('common:state.noData')

  const details = [
    { label: t('masterData.speciesLabel'), value: tree.species || noData },
    { label: t('masterData.numberLabel'), value: tree.number || noData },
    { label: t('masterData.plantingYearLabel'), value: `${tree.plantingYear}` },
    {
      label: t('masterData.dataSourceLabel'),
      value: tree.provider ?? t('masterData.manuallyCreated'),
    },
    {
      label: t('masterData.coordinatesLabel'),
      value: `${tree.latitude.toFixed(6)}, ${tree.longitude.toFixed(6)}`,
    },
    {
      label: t('masterData.lastUpdateLabel'),
      value: format(new Date(tree.updatedAt), 'dd.MM.yyyy', { locale: dateLocale }),
    },
  ]

  const notPlantedYet = irrigationPlantingYearIsFuture(tree.plantingYear)

  return (
    <Card variant="outlined">
      <CardHeader>
        <CardTitle className="flex flex-wrap items-center gap-2">
          {t('masterData.title')}
          {notPlantedYet && <Badge variant="muted">{t('masterData.notPlantedYetBadge')}</Badge>}
        </CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-y-4">
        <DetailedList details={details} columns={1} />
        {notPlantedYet && (
          <Alert variant="info" size="compact">
            <AlertDescription>
              {t('masterData.notPlantedYetNote', { year: tree.plantingYear })}
            </AlertDescription>
          </Alert>
        )}
      </CardContent>
    </Card>
  )
}

export default TreeMasterDataCard
