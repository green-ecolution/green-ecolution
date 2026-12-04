import { useState, type ReactNode } from 'react'
import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { Check, X } from 'lucide-react'
import { Badge, Button, cn } from '@green-ecolution/ui'
import { routerLink } from '../routerLink'
import { mandatorySteps, type SetupStep, type SetupStepKey } from './setupSteps'

export interface SetupChecklistSlot {
  steps: readonly SetupStep[]
  /** The step the pointer or keyboard focus is on, in the list or in the slot. */
  activeStep: SetupStepKey | null
  onActiveStepChange: (key: SetupStepKey | null) => void
}

interface SetupChecklistProps {
  steps: readonly SetupStep[]
  onClose: () => void
  /** Rendered right of the list from `lg` up, below it on smaller screens. */
  children?: ReactNode | ((slot: SetupChecklistSlot) => ReactNode)
}

interface StepRowProps {
  step: SetupStep
  number: number
  active: boolean
  onActiveChange: (active: boolean) => void
}

const StepRow = ({ step, number, active, onActiveChange }: StepRowProps) => {
  const { t, i18n } = useTranslation('dashboard')
  const open = !step.done
  const [hovered, setHovered] = useState(false)
  const [focused, setFocused] = useState(false)
  // Hover and focus both keep the row active; it clears only when neither is left.
  const engage = (nextHovered: boolean, nextFocused: boolean) => {
    setHovered(nextHovered)
    setFocused(nextFocused)
    onActiveChange(nextHovered || nextFocused)
  }
  const focusProps = {
    onFocus: () => engage(hovered, true),
    onBlur: () => engage(hovered, false),
  }
  return (
    <li
      onPointerEnter={() => engage(true, focused)}
      onPointerLeave={() => engage(false, focused)}
      className={cn(
        '-mx-2.5 flex items-start gap-3.5 rounded-xl border-t border-dark-100 px-2.5 py-3 transition-colors duration-quick ease-out first:border-t-0 motion-reduce:transition-none',
        active && 'bg-green-dark-50',
      )}
    >
      {step.done ? (
        <span className="inline-flex size-7 shrink-0 items-center justify-center rounded-full bg-green-dark text-white">
          <Check aria-hidden className="size-4" />
          <span className="sr-only">{t('setup.done')}</span>
        </span>
      ) : (
        <span className="inline-flex size-7 shrink-0 items-center justify-center rounded-full border-2 border-dark-100 text-sm font-bold text-dark-600">
          <span aria-hidden>{number}</span>
          <span className="sr-only">{t('setup.open')}</span>
        </span>
      )}
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => onActiveChange(true)}
            {...focusProps}
            className={cn(
              'min-h-11 rounded-md text-left font-semibold focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2',
              step.done ? 'text-dark-600' : 'text-dark',
            )}
          >
            {i18n.t(step.titleKey)}
          </button>
          {step.optional && <Badge variant="outline-dark">{t('setup.recommended')}</Badge>}
        </div>
        <span className="text-sm text-dark-600">
          {open && !step.allowed ? t('setup.noRight') : i18n.t(step.textKey)}
        </span>
      </div>
      {open && step.link && step.actionKey && (
        <Button asChild variant="outline" className="min-h-11 shrink-0 self-center px-3">
          <Link {...routerLink(step.link)} {...focusProps}>
            {i18n.t(step.actionKey)}
          </Link>
        </Button>
      )}
    </li>
  )
}

/** The mandatory steps count towards the progress; the recommended ones are listed but never block it. */
const SetupChecklist = ({ steps, onClose, children }: SetupChecklistProps) => {
  const { t } = useTranslation('dashboard')
  const [activeStep, setActiveStep] = useState<SetupStepKey | null>(null)
  const mandatory = mandatorySteps(steps)
  const done = mandatory.filter((step) => step.done).length
  const percent = mandatory.length === 0 ? 0 : Math.round((done / mandatory.length) * 100)
  const slot = children
    ? typeof children === 'function'
      ? children({ steps, activeStep, onActiveStepChange: setActiveStep })
      : children
    : null

  return (
    <section
      aria-labelledby="dashboard-setup"
      className="relative grid gap-7 rounded-2xl border border-dark-50 bg-white p-5 shadow-cards lg:grid-cols-12 lg:p-7"
    >
      <div className="flex min-w-0 flex-col gap-5 lg:col-span-5">
        <div className="flex flex-col gap-2 pr-10 lg:pr-0">
          <h2 id="dashboard-setup" className="font-lato text-2xl font-bold text-dark">
            {t('setup.title')}
          </h2>
          <p className="text-dark-600">{t('setup.intro')}</p>
        </div>
        <div className="flex flex-col gap-2">
          <span className="text-sm font-semibold">
            {t('setup.progress', { done, total: mandatory.length })}
          </span>
          <div
            role="progressbar"
            aria-label={t('setup.progressLabel')}
            aria-valuenow={done}
            aria-valuemin={0}
            aria-valuemax={mandatory.length}
            className="h-2 overflow-hidden rounded-full bg-dark-50"
          >
            <div
              className="h-full rounded-full bg-green-dark transition-[width] duration-base motion-reduce:transition-none"
              style={{ width: `${percent}%` }}
            />
          </div>
        </div>
        <ol className="flex flex-col">
          {steps.map((step, index) => (
            <StepRow
              key={step.key}
              step={step}
              number={index + 1}
              active={activeStep === step.key}
              onActiveChange={(active) =>
                setActiveStep((current) =>
                  active ? step.key : current === step.key ? null : current,
                )
              }
            />
          ))}
        </ol>
      </div>
      {slot && <div className="min-w-0 lg:col-span-7">{slot}</div>}
      <Button
        variant="ghost"
        size="icon"
        onClick={onClose}
        aria-label={t('setup.close')}
        className="absolute right-1.5 top-1.5 z-10 size-11 rounded-full bg-white/90 text-dark-600 hover:bg-dark-50 hover:text-dark [&_svg]:size-5"
      >
        <X aria-hidden />
      </Button>
    </section>
  )
}

export default SetupChecklist
