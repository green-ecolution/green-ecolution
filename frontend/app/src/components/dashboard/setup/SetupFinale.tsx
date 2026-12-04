import { useEffect, useRef, useState, type ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@green-ecolution/ui'
import { SetupCloseButton, type SetupChecklistSlot } from './SetupChecklist'
import { SetupPointerContext } from './setupPointer'
import type { SetupStepKey } from './setupSteps'

interface SetupFinaleProps {
  onClose: () => void
  onShown: () => void
  /** Take the keyboard focus onto "Zur Startseite", handed on by the message before. */
  takeFocus?: boolean
  /** The town over the full width of the card. */
  children: (slot: Omit<SetupChecklistSlot, 'steps'>) => ReactNode
}

/** Shown once, when the last mandatory step is done; both buttons end it for good. */
const SetupFinale = ({ onClose, onShown, takeFocus = false, children }: SetupFinaleProps) => {
  const { t } = useTranslation('dashboard')
  const [activeStep, setActiveStep] = useState<SetupStepKey | null>(null)
  const pointerInside = useRef(false)
  const action = useRef<HTMLButtonElement>(null)
  const reported = useRef(false)
  useEffect(() => {
    if (reported.current) return
    reported.current = true
    onShown()
  }, [onShown])
  useEffect(() => {
    if (takeFocus) action.current?.focus()
  }, [takeFocus])

  return (
    <section
      aria-labelledby="dashboard-setup-finale"
      onPointerEnter={() => {
        pointerInside.current = true
      }}
      onPointerLeave={() => {
        pointerInside.current = false
      }}
      className="flex flex-col gap-6 rounded-2xl border border-dark-50 bg-white p-5 shadow-cards lg:p-7"
    >
      <div className="flex items-start gap-3">
        <div className="flex min-w-0 flex-1 flex-col gap-4 md:flex-row md:items-end md:justify-between md:gap-8">
          <div role="status" className="flex max-w-2xl flex-col gap-2">
            <h2
              id="dashboard-setup-finale"
              className="font-lato text-2xl font-bold text-dark lg:text-3xl"
            >
              {t('setup.finale.title')}
            </h2>
            <p className="m-0 text-dark-600">{t('setup.finale.text')}</p>
          </div>
          <Button
            ref={action}
            onClick={onClose}
            className="min-h-11 shrink-0 self-start md:self-auto"
          >
            {t('setup.finale.action')}
          </Button>
        </div>
        <SetupCloseButton onClick={onClose} />
      </div>
      <div className="min-w-0">
        <SetupPointerContext value={pointerInside}>
          {children({ activeStep, onActiveStepChange: setActiveStep })}
        </SetupPointerContext>
      </div>
    </section>
  )
}

export default SetupFinale
