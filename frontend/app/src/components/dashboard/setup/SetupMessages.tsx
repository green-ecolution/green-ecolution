import { useEffect, useRef, useState } from 'react'
import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { Check, MapPinPlus } from 'lucide-react'
import { Button } from '@green-ecolution/ui'
import type { I18nKey } from '@green-ecolution/module-kit/modules/types'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { routerLink } from '../routerLink'
import { MESSAGE_SECONDS, type SetupMessage } from './messageQueue'
import type { SetupStep, SetupStepKey } from './setupSteps'
import { useDocumentVisible, useOnScreen } from './useOnScreen'
import { useReducedMotion } from './useReducedMotion'

const CORE_TEXTS: Partial<Record<SetupStepKey, { place: I18nKey; done: I18nKey }>> = {
  station: { place: 'dashboard:setup.town.station.place', done: 'dashboard:setup.station.done' },
  vehicle: { place: 'dashboard:setup.town.vehicle.place', done: 'dashboard:setup.vehicle.done' },
  sensor: { place: 'dashboard:setup.town.sensor.place', done: 'dashboard:setup.sensor.done' },
}

const openForCaller = (step: SetupStep) => step.known && !step.done && step.link !== undefined

/**
 * An announcement offers its own step while it is open, everything else the next open
 * mandatory one. Never an optional step: after the last mandatory one the finale follows
 * "Weiter", and a link away would skip it.
 */
function nextStep(message: SetupMessage, steps: readonly SetupStep[]): SetupStep | undefined {
  if (message.kind === 'announce' && openForCaller(message.step)) return message.step
  return steps.find(
    (step) => !step.optional && step.key !== message.step.key && openForCaller(step),
  )
}

function useMessageTexts({ kind, step }: SetupMessage): { title: string; text?: string } {
  const { t, i18n } = useTranslation('dashboard')
  const { manifests } = useActiveModules()
  const manifest = manifests.find(({ key }) => key === step.module)
  const town = manifest?.dashboard?.setupStep?.town
  const translated = (key: I18nKey | undefined) => (key ? i18n.t(key) : undefined)

  if (kind === 'announce') {
    return {
      title: t('setup.announce.title', { module: translated(manifest?.labelKey) ?? step.module }),
      text: translated(town?.announceKey),
    }
  }
  const core = CORE_TEXTS[step.key]
  const place = core?.place ?? town?.placeKey
  return {
    title: translated(place) ?? i18n.t(step.titleKey),
    text: translated(core?.done ?? town?.doneKey),
  }
}

/** Ends by itself after `MESSAGE_SECONDS` of not being `held`; never under reduced motion. */
function useAutoContinue(onContinue: () => void, held: boolean, reduced: boolean) {
  const remaining = useRef(MESSAGE_SECONDS * 1000)
  useEffect(() => {
    if (held || reduced) return
    const started = Date.now()
    const timer = setTimeout(onContinue, remaining.current)
    return () => {
      clearTimeout(timer)
      remaining.current -= Date.now() - started
    }
  }, [onContinue, held, reduced])
}

interface SetupMessageCardProps {
  message: SetupMessage
  /** The steps as they really are, to find the next one. */
  steps: readonly SetupStep[]
  /** `handOff`: the person ended it with "Weiter" by keyboard, so the focus moves on with them. */
  onContinue: (handOff: boolean) => void
  /** Take the keyboard focus onto "Weiter", handed on by the message before. */
  takeFocus?: boolean
}

/** Key it by the message, so every message gets its own time. */
export function SetupMessageCard({
  message,
  steps,
  onContinue,
  takeFocus = false,
}: SetupMessageCardProps) {
  const { t, i18n } = useTranslation('dashboard')
  const { title, text } = useMessageTexts(message)
  const next = nextStep(message, steps)
  const reduced = useReducedMotion()
  const [pointerOn, setPointerOn] = useState(false)
  const [focusOn, setFocusOn] = useState(false)
  const card = useRef<HTMLDivElement>(null)
  const onScreen = useOnScreen(card)
  const visible = useDocumentVisible()
  // Nobody sees a card below the fold or in a background tab, so its time must not run out there.
  const held = pointerOn || focusOn || !onScreen || !visible
  const continueButton = useRef<HTMLButtonElement>(null)
  useEffect(() => {
    if (takeFocus) continueButton.current?.focus()
  }, [takeFocus])
  useAutoContinue(() => onContinue(false), held, reduced)
  const focusProps = { onFocus: () => setFocusOn(true), onBlur: () => setFocusOn(false) }
  const Icon = message.kind === 'celebrate' ? Check : MapPinPlus

  return (
    <div
      ref={card}
      data-message={message.kind}
      onPointerEnter={() => setPointerOn(true)}
      onPointerLeave={() => setPointerOn(false)}
      className="relative overflow-hidden rounded-xl border border-dark-100 bg-white shadow-cards"
    >
      <div className="flex flex-col gap-3 px-4 pt-3.5 pb-4">
        <div className="flex items-start gap-2.5">
          <span className="inline-flex size-7 shrink-0 items-center justify-center rounded-full bg-green-dark text-white">
            <Icon aria-hidden className="size-4" />
          </span>
          <span className="pt-0.5 font-bold leading-snug text-dark">{title}</span>
        </div>
        {text && <p className="m-0 text-sm leading-snug text-dark-700">{text}</p>}
        <div className="flex flex-col gap-1.5">
          {next?.link && (
            <Button
              asChild
              className="h-auto min-h-11 px-3 py-2.5 text-center leading-snug whitespace-normal"
            >
              <Link {...routerLink(next.link)} onClick={() => onContinue(false)} {...focusProps}>
                {t('setup.message.next', { title: i18n.t(next.titleKey) })}
              </Link>
            </Button>
          )}
          <Button
            ref={continueButton}
            variant={next ? 'ghost' : 'outline'}
            className="min-h-11"
            // Keyboard activation clicks with `detail` 0; a mouse click must not hold the next message.
            onClick={(event) => onContinue(event.detail === 0)}
            {...focusProps}
          >
            {t('setup.message.continue')}
          </Button>
        </div>
      </div>
      {!reduced && (
        <div
          aria-hidden
          className="absolute inset-x-0 bottom-0 h-1 origin-left bg-green-light"
          style={{
            animation: `setup-message-time ${MESSAGE_SECONDS}s linear forwards`,
            animationPlayState: held ? 'paused' : 'running',
          }}
        />
      )}
    </div>
  )
}
