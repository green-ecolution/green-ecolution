import { useQuery } from '@tanstack/react-query'
import { defineTargetAssignDialog } from '@green-ecolution/module-kit/components/sensor/defineTargetAssignDialog'
import type { TargetPickerDialogProps } from '@green-ecolution/module-kit/modules/types'
import { wasteBinQueries } from '../../api/queries'
import BinPickList from './BinPickList'
import { binSelection } from './useBinSelection'

const BinPicker = ({ sensor, selectedId, onSelect }: TargetPickerDialogProps) => {
  const { data, isLoading, isError, refetch } = useQuery(wasteBinQueries.markers())

  return (
    <BinPickList
      bins={data ?? []}
      loading={isLoading}
      failed={isError}
      onRetry={() => void refetch()}
      selectedId={selectedId}
      sensorId={sensor.id}
      onSelect={(bin) => onSelect(binSelection(bin))}
    />
  )
}

const SensorBinAssignDialog = defineTargetAssignDialog({
  Picker: BinPicker,
  size: 'default',
  texts: {
    activate: {
      title: 'waste:sensor.binAssignDialog.activate.title',
      description: 'waste:sensor.binAssignDialog.activate.description',
      confirm: 'waste:sensor.binAssignDialog.activate.confirm',
    },
    reassign: {
      title: 'waste:sensor.binTexts.reassignAction',
      description: 'waste:sensor.binAssignDialog.reassign.description',
      confirm: 'waste:sensor.binAssignDialog.reassign.confirm',
    },
    saving: 'waste:sensor.binAssignDialog.saving',
  },
})

export default SensorBinAssignDialog
