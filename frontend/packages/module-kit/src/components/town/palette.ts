export const townColors = {
  road: '#4C7741',
  roadLine: '#DCE3C9',
  kerb: '#E4E7DA',
  depot: '#3D5F35',
  depotRoof: '#34522D',
  depotDoor: '#5C7F52',
  stop: '#658A58',
  refill: '#ACB63B',
  refillCabinet: '#8E962F',
  block: '#EAEDE2',
  blockTop: '#F6F7F1',
  blockShaded: '#DFE3D6',
  blockRoof: '#D9DDCE',
  blockGableRoof: '#C9CFBD',
  window: '#AFC4B8',
  windowFrame: '#F7F8F2',
  door: '#7A8F6E',
  unitTop: '#E7EBDC',
  unitLit: '#DCE1CF',
  unitShaded: '#CFD5C1',
  ground: '#F3F5EC',
  groundSide: '#E2E6D6',
  lawn: '#C9DBB0',
  treePitSoil: '#A8906E',
  treePitKerb: '#D8DBCB',
  treeTrunk: '#8A6E52',
  treeCanopy: '#82AD66',
  treeCanopyLit: '#95BC75',
  treeCanopyDark: '#66914F',
  treeCanopyDeep: '#557E42',
  shadow: '#2C4726',
  vehicleBody: '#2C4726',
  vehicleTrim: '#3B5C33',
  vehicleTank: '#F1F3EA',
  vehicleTankBand: '#DDE2D2',
  vehicleGlass: '#C7D6CB',
  vehicleWheel: '#243722',
  vehicleHub: '#B9C1B0',
  vehicleLamp: '#F6F1D6',
} as const

// Pale walls in four near tones: enough for neighbouring blocks to read as
// separate houses without any of them competing with the vehicle.
export const blockTones = ['#EAEDE2', '#E3E4D6', '#EDEBE0', '#DEE3D9'] as const

export type PinTone = 'ok' | 'warn' | 'alert' | 'info'

export const pinColors: Record<PinTone, string> = {
  ok: '#4CAF50',
  warn: '#F2C230',
  alert: '#E5484D',
  info: '#5B9BC8',
}
