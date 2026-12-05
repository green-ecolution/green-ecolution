import type { ReactNode } from 'react'
import { X } from 'lucide-react'
import { useTranslation } from 'react-i18next'

interface MapPopupProps {
  label: string
  title: string
  onClose: () => void
  children: ReactNode
}

const MapPopup = ({ label, title, onClose, children }: MapPopupProps) => {
  const { t } = useTranslation('common', { keyPrefix: 'map.popup' })
  return (
    <section
      aria-label={label}
      className="absolute bottom-[calc(1.5rem_+_var(--map-bottom-inset,0px))] left-1/2 z-10 flex w-72 -translate-x-1/2 flex-col gap-3 rounded-xl bg-white p-4 shadow-cards"
    >
      <div className="flex items-start justify-between gap-2">
        <h2 className="text-lg font-semibold">{title}</h2>
        <button
          type="button"
          onClick={onClose}
          aria-label={t('close')}
          className="rounded p-1 text-dark-600 hover:bg-dark-50"
        >
          <X aria-hidden className="size-4" />
        </button>
      </div>
      {children}
    </section>
  )
}

export default MapPopup
