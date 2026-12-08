import { useQuery } from '@tanstack/react-query'
import { defineTargetAssignDialog } from '@green-ecolution/module-kit/components/sensor/defineTargetAssignDialog'
import type { TargetPickerDialogProps } from '@green-ecolution/module-kit/modules/types'
import { binQueries } from '../../api/queries'
import BinPickList from './BinPickList'
import { binSelection } from './useBinSelection'

const BinPicker = ({ sensor, selectedId, onSelect }: TargetPickerDialogProps) => {
  const { data, isLoading, isError, refetch } = useQuery(binQueries.markers())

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
      title: 'bins:sensor.binAssignDialog.activate.title',
      description: 'bins:sensor.binAssignDialog.activate.description',
      confirm: 'bins:sensor.binAssignDialog.activate.confirm',
    },
    reassign: {
      title: 'bins:sensor.binTexts.reassignAction',
      description: 'bins:sensor.binAssignDialog.reassign.description',
      confirm: 'bins:sensor.binAssignDialog.reassign.confirm',
    },
    saving: 'bins:sensor.binAssignDialog.saving',
  },
})

export default SensorBinAssignDialog
