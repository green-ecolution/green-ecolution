import { useTranslation } from 'react-i18next'
import { useCurrentUser } from '@green-ecolution/module-kit/lib/auth/useCurrentUser'
import { intlLocale } from '@green-ecolution/module-kit/lib/i18n/format'
import { useNow } from './useNow'

const greetingFor = (hour: number) => {
  if (hour >= 5 && hour < 11) return 'greeting.morning' as const
  if (hour >= 11 && hour < 18) return 'greeting.day' as const
  return 'greeting.evening' as const
}

const DashboardHeader = () => {
  const { t, i18n } = useTranslation('dashboard')
  const { firstName } = useCurrentUser()
  const now = useNow()
  const greeting = t(greetingFor(now.getHours()))
  const date = new Intl.DateTimeFormat(intlLocale(i18n.language), {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
  }).format(now)

  return (
    <div className="flex flex-col gap-2">
      <p className="text-sm text-dark-600">{date}</p>
      <h1 className="font-lato text-3xl font-bold leading-tight tracking-tight text-dark lg:text-5xl">
        {firstName ? t('greeting.withName', { greeting, name: firstName }) : greeting}
      </h1>
    </div>
  )
}

export default DashboardHeader
