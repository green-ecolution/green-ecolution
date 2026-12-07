import { useState, type ComponentType } from 'react'
import { useTranslation } from 'react-i18next'
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  InlineAlert,
} from '@green-ecolution/ui'
import type {
  I18nKey,
  SelectedTarget,
  TargetAssignDialogProps,
  TargetPickerDialogProps,
} from '../../modules/types'

interface ModeTexts {
  title: I18nKey
  description: I18nKey
  confirm: I18nKey
}

interface TargetAssignDialogConfig {
  /** Remounted on every open, so its local state starts fresh. */
  Picker: ComponentType<TargetPickerDialogProps>
  texts: { activate: ModeTexts; reassign: ModeTexts; saving: I18nKey }
  size: 'default' | 'wide'
}

const SIZE_CLASSES = {
  default: 'flex h-[88vh] max-w-md flex-col gap-0 p-0 sm:h-[70vh] sm:max-w-xl',
  wide: 'flex h-[88vh] max-w-md flex-col gap-0 p-0 sm:h-[78vh] sm:max-w-3xl',
}

export const defineTargetAssignDialog = ({
  Picker,
  texts,
  size,
}: TargetAssignDialogConfig): ComponentType<TargetAssignDialogProps> => {
  const TargetAssignDialog = ({
    open,
    onOpenChange,
    mode,
    sensor,
    pending,
    error,
    onConfirm,
  }: TargetAssignDialogProps) => {
    const { t, i18n } = useTranslation('common')
    const translate = (key: I18nKey) => i18n.t(key)
    const [selected, setSelected] = useState<SelectedTarget | null>(null)
    const copy = texts[mode]
    const changeOpen = (next: boolean) => {
      if (!next) setSelected(null)
      onOpenChange(next)
    }

    return (
      <Dialog open={open} onOpenChange={changeOpen}>
        <DialogContent className={SIZE_CLASSES[size]}>
          <DialogHeader className="px-6 pb-3 pt-6">
            <DialogTitle>{translate(copy.title)}</DialogTitle>
            <DialogDescription>{translate(copy.description)}</DialogDescription>
          </DialogHeader>

          <div className="flex min-h-0 flex-1 flex-col px-6 pb-2">
            <Picker
              key={open ? 'open' : 'closed'}
              mode={mode}
              sensor={sensor}
              selectedId={selected?.target.id ?? null}
              onSelect={setSelected}
            />
          </div>

          <DialogFooter className="flex-col gap-3 px-6 py-4 sm:flex-row sm:items-center sm:justify-end">
            {error && <InlineAlert variant="destructive" description={error} />}
            <Button variant="outline" onClick={() => changeOpen(false)} disabled={pending}>
              {t('actions.cancel')}
            </Button>
            <Button disabled={!selected || pending} onClick={() => selected && onConfirm(selected)}>
              {pending ? translate(texts.saving) : translate(copy.confirm)}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    )
  }
  return TargetAssignDialog
}
