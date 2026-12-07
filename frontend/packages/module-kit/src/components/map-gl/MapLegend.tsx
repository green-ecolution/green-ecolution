import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'

export interface MapLegendSection {
  heading: string
  groups: { label: string; color: string }[][]
}

interface MapLegendProps {
  sections: MapLegendSection[]
}

// Two modules may share a heading, so repeats get an occurrence suffix.
const withKeys = (sections: MapLegendSection[]) => {
  const seen = new Map<string, number>()
  return sections.map((section) => {
    const occurrence = seen.get(section.heading) ?? 0
    seen.set(section.heading, occurrence + 1)
    return { ...section, key: `${section.heading}#${occurrence}` }
  })
}

const Rule = () => <div aria-hidden className="my-2 h-px bg-dark-800/10" />

const MapLegend = ({ sections }: MapLegendProps) => {
  const { t } = useTranslation('common', { keyPrefix: 'map.legend' })
  const [open, setOpen] = useState(false)
  const rootRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!open) return
    const onPointerDown = (e: PointerEvent) => {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
        setOpen(false)
      }
    }
    document.addEventListener('pointerdown', onPointerDown)
    return () => document.removeEventListener('pointerdown', onPointerDown)
  }, [open])

  if (sections.length === 0) return null

  const keyed = withKeys(sections)

  return (
    <div
      ref={rootRef}
      className="absolute bottom-[calc(1.5rem_+_var(--map-bottom-inset,0px))] left-4 z-10 flex flex-col items-start gap-2 lg:bottom-10 lg:left-10"
    >
      {open && (
        <div
          role="region"
          aria-label={t('regionAriaLabel')}
          className="w-52 rounded-xl bg-white p-4 shadow-cards"
        >
          {keyed.map(({ key, heading, groups }, index) => (
            <section key={key}>
              {index > 0 && <Rule />}
              <p className="text-sm font-semibold text-dark-800">{heading}</p>
              {groups.map((rows, groupIndex) => (
                <div key={rows.map(({ label }) => label).join()}>
                  {groupIndex > 0 && <Rule />}
                  <ul className={`${groupIndex === 0 ? 'mt-2 ' : ''}flex flex-col gap-1.5`}>
                    {rows.map(({ label, color }) => (
                      <li key={label} className="flex items-center gap-2">
                        <span
                          aria-hidden
                          className="size-3 shrink-0 rounded-full"
                          style={{ backgroundColor: color }}
                        />
                        <span className="text-sm text-dark-800">{label}</span>
                      </li>
                    ))}
                  </ul>
                </div>
              ))}
            </section>
          ))}
        </div>
      )}
      <button
        type="button"
        aria-expanded={open}
        aria-label={open ? t('hide') : t('show')}
        onClick={() => setOpen((v) => !v)}
        className="grid size-9 place-items-center rounded-full bg-white shadow-cards"
      >
        <span aria-hidden className="text-base font-bold text-dark-800">
          ?
        </span>
      </button>
    </div>
  )
}

export default MapLegend
