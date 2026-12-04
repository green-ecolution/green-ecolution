import { useLocation, Link } from '@tanstack/react-router'
import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { infoQueries } from '@green-ecolution/module-kit/api/queries'
import { useSidebarCollapsed } from '@/hooks/useSidebarCollapsed'

interface NavItemInternal {
  to: '/help'
  label: string
}

interface NavItemExternal {
  url: string
  label: string
}

type NavItem = NavItemInternal | NavItemExternal

function Footer() {
  const location = useLocation()
  const isMapPage = location.pathname.includes('/map')
  // A plugin view already stretches to the footer, so the usual gap after page
  // content would only shrink the frame.
  const isPluginView = location.pathname.startsWith('/plugin/')
  const collapsed = useSidebarCollapsed()
  const { data: appInfo } = useQuery(infoQueries.app())
  const { t } = useTranslation('navigation')

  const version = appInfo?.version?.startsWith('v')
    ? appInfo.version
    : `v${appInfo?.version ?? t('footer.versionUnknown')}`

  const navItems: NavItem[] = [
    {
      to: '/help',
      label: t('footer.handbook'),
    },
    {
      url: 'mailto:info@green-ecolution.de',
      label: t('footer.contact'),
    },
    {
      url: 'https://green-ecolution.de/impressum',
      label: t('footer.imprint'),
    },
    {
      url: 'https://green-ecolution.de/datenschutz',
      label: t('footer.privacy'),
    },
  ]

  return (
    <footer
      className={`bg-white transition-[padding] ease-in-out duration-300 motion-reduce:transition-none ${isPluginView ? '' : 'mt-16'} ${collapsed ? 'lg:pl-[4.5rem]' : 'lg:pl-[16rem]'} ${isMapPage ? 'hidden' : ''}`}
    >
      <div className="container text-sm border-t border-dark-50 py-4 lg:flex lg:justify-between lg:items-center">
        <p className="text-dark-600 mb-5 lg:mb-0">{t('footer.tagline', { version })}</p>
        <nav aria-label={t('footer.nav')}>
          <ul className="flex flex-wrap gap-x-4">
            {navItems.map((navItem) => (
              <li key={'to' in navItem ? navItem.to : navItem.url}>
                {'to' in navItem ? (
                  <Link
                    to={navItem.to}
                    className="text-dark-600 transition-colors duration-quick ease-out hover:text-dark-800"
                  >
                    {navItem.label}
                  </Link>
                ) : (
                  <a
                    href={navItem.url}
                    target="_blank"
                    className="text-dark-600 transition-colors duration-quick ease-out hover:text-dark-800"
                  >
                    {navItem.label}
                  </a>
                )}
              </li>
            ))}
          </ul>
        </nav>
      </div>
    </footer>
  )
}

export default Footer
