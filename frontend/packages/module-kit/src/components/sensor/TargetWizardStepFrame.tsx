import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { Loader2, MapPin } from 'lucide-react'
import { AccuracyBadge, Button } from '@green-ecolution/ui'
import GeolocationPermissionNotice from '../geolocation/GeolocationPermissionNotice'
import type { I18nKey, TargetWizardStepProps } from '../../modules/types'

interface TargetWizardStepFrameProps extends Pick<
  TargetWizardStepProps,
  'position' | 'geolocationStatus' | 'geolocationError' | 'onRelocate'
> {
  texts: { title: I18nKey; description: I18nKey; relocate: I18nKey; locating: I18nKey }
  children?: ReactNode
}

const TargetWizardStepFrame = ({
  position,
  geolocationStatus: status,
  geolocationError: errorMessage,
  onRelocate,
  texts,
  children,
}: TargetWizardStepFrameProps) => {
  const { i18n } = useTranslation()
  const gpsNotice: 'denied' | 'unsupported' | 'error' | null =
    status === 'denied' || status === 'unsupported' || status === 'error' ? status : null
  const gpsPending = !position && !gpsNotice

  return (
    <div className="space-y-6">
      <header className="space-y-2">
        <h1 className="font-lato text-3xl font-bold lg:text-4xl">{i18n.t(texts.title)}</h1>
        <p className="max-w-prose text-sm text-muted-foreground">{i18n.t(texts.description)}</p>
      </header>

      {position && (
        <div className="flex items-center gap-3 text-sm">
          <AccuracyBadge accuracyMeters={position.accuracy} />
          <Button variant="link" size="sm" className="h-auto px-0" onClick={onRelocate}>
            <MapPin className="size-4" />
            {i18n.t(texts.relocate)}
          </Button>
        </div>
      )}

      {gpsPending && (
        <div
          role="status"
          aria-live="polite"
          className="flex items-center gap-3 text-sm text-muted-foreground"
        >
          <Loader2 className="size-5 animate-spin" aria-hidden />
          {i18n.t(texts.locating)}
        </div>
      )}

      {gpsNotice && (
        <GeolocationPermissionNotice
          status={gpsNotice}
          errorMessage={errorMessage}
          onRetry={gpsNotice === 'unsupported' ? undefined : onRelocate}
        />
      )}

      {children}
    </div>
  )
}

export default TargetWizardStepFrame
