import { useEffect, useRef, useState, type ReactNode } from 'react'
import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { Check, X } from 'lucide-react'
import { Badge, Button, cn } from '@green-ecolution/ui'
import { routerLink } from '../routerLink'
import { SetupPointerContext } from './setupPointer'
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
  /** The step whose row takes the keyboard focus, handed on by a message that ended; it does not become active. */
  focusStep?: SetupStepKey | null
  /** The row has taken the focus; until `focusStep` changes it is not taken again. */
  onFocusTaken?: () => void
  /** Rendered right of the list from `lg` up, below it on smaller screens. */
  children?: ReactNode | ((slot: SetupChecklistSlot) => ReactNode)
}

interface StepRowProps {
  step: SetupStep
  number: number
  active: boolean
  takesFocus: boolean
  onFocusTaken: () => void
  onActiveChange: (active: boolean) => void
}

const StepRow = ({
  step,
  number,
  active,
  takesFocus,
  onFocusTaken,
  onActiveChange,
}: StepRowProps) => {
  const { t, i18n } = useTranslation('dashboard')
  // The row itself, not its title: focusing the title would activate the step and move the camera.
  const row = useRef<HTMLLIElement>(null)
  useEffect(() => {
    if (!takesFocus) return
    row.current?.focus()
    onFocusTaken()
  }, [takesFocus, onFocusTaken])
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
      ref={row}
      tabIndex={-1}
      onPointerEnter={() => engage(true, focused)}
      onPointerLeave={() => engage(false, focused)}
      className={cn(
        '-mx-2.5 flex items-start gap-3.5 rounded-xl border-t border-dark-100 px-2.5 py-3 transition-colors duration-quick ease-out first:border-t-0 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring motion-reduce:transition-none',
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

export const SetupCloseButton = ({ onClick }: { onClick: () => void }) => {
  const { t } = useTranslation('dashboard')
  return (
    <Button
      variant="ghost"
      size="icon"
      onClick={onClick}
      aria-label={t('setup.close')}
      className="-mr-2 -mt-2 size-11 shrink-0 rounded-full text-dark-600 hover:bg-dark-50 hover:text-dark lg:-mr-3 lg:-mt-3 [&_svg]:size-5"
    >
      <X aria-hidden />
    </Button>
  )
}

const noop = () => undefined

/** The mandatory steps count towards the progress; the recommended ones are listed but never block it. */
const SetupChecklist = ({
  steps,
  onClose,
  focusStep = null,
  onFocusTaken = noop,
  children,
}: SetupChecklistProps) => {
  const { t } = useTranslation('dashboard')
  const [activeStep, setActiveStep] = useState<SetupStepKey | null>(null)
  const pointerInside = useRef(false)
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
      onPointerEnter={() => {
        pointerInside.current = true
      }}
      onPointerLeave={() => {
        pointerInside.current = false
      }}
      className="grid gap-x-7 gap-y-6 rounded-2xl border border-dark-50 bg-white p-5 shadow-cards lg:grid-cols-12 lg:p-7"
    >
      {/* Its own row, so the X never reaches into the town beside the list. */}
      <div className="flex items-start gap-3 lg:col-span-12">
        <div className="flex min-w-0 flex-1 flex-col gap-2">
          <h2 id="dashboard-setup" className="font-lato text-2xl font-bold text-dark">
            {t('setup.title')}
          </h2>
          <p className="m-0 max-w-3xl text-dark-600">{t('setup.intro')}</p>
        </div>
        <SetupCloseButton onClick={onClose} />
      </div>
      <div className="flex min-w-0 flex-col gap-5 lg:col-span-5">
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
              takesFocus={focusStep === step.key}
              onFocusTaken={onFocusTaken}
              onActiveChange={(active) =>
                setActiveStep((current) =>
                  active ? step.key : current === step.key ? null : current,
                )
              }
            />
          ))}
        </ol>
      </div>
      {slot && (
        <div className="min-w-0 lg:col-span-7">
          <SetupPointerContext value={pointerInside}>{slot}</SetupPointerContext>
        </div>
      )}
    </section>
  )
}

export default SetupChecklist
