import useStore from '@/store/store'
import { useMediaQuery } from '@green-ecolution/module-kit/hooks/useMediaQuery'

export function useSidebarCollapsed(): boolean {
  const userChoice = useStore((s) => s.sidebarCollapsed)
  const isDesktop = useMediaQuery('(min-width: 1280px)')
  return userChoice ?? !isDesktop
}
