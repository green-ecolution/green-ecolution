import { Suspense, useCallback } from 'react'
import { useLocation, useNavigate } from '@tanstack/react-router'
import { useBinsMapSearch } from '../../lib/mapSearch'
import BinPopup from './BinPopup'

const BinsMapOverlay = () => {
  const { pathname } = useLocation()
  const navigate = useNavigate()
  const { bin } = useBinsMapSearch()
  const isIndex = pathname === '/map' || pathname === '/map/'

  const close = useCallback(() => {
    navigate({ to: '/map', search: (prev) => ({ ...prev, bin: undefined }) }).catch((error) =>
      console.error('Navigation failed:', error),
    )
  }, [navigate])

  if (!isIndex || !bin) return null
  return (
    <Suspense fallback={null}>
      <BinPopup binId={bin} onClose={close} />
    </Suspense>
  )
}

export default BinsMapOverlay
