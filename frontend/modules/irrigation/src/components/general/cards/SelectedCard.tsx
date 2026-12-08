import React from 'react'
import { SelectedCardTree } from '@green-ecolution/module-trees/public'
import SelectedCardCluster from './selected_card/SelectedCardTreeCluster'

export interface SelectedCardProps {
  id: string
  type: 'tree' | 'cluster'
  onClick?: (id: string) => void
}

const SelectedCard: React.FC<SelectedCardProps> = ({ onClick, id, type }) => {
  if (type === 'tree') {
    return <SelectedCardTree onClick={onClick} id={id} />
  } else {
    return <SelectedCardCluster onClick={onClick} id={id} />
  }
}

export default SelectedCard
