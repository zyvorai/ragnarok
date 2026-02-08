export interface VirtualMachine {
  id: string
  name: string
  namespace: string
  status: string
  cpu: number
  memory: string
  disk: string
  ip_address?: string
  node?: string
  image: string
  created_at: string
  updated_at: string
}

export interface VmListResponse {
  vms: VirtualMachine[]
  total: number
}

export interface Network {
  name: string
  namespace: string
  network_type: string
  cidr?: string
  vlan_id?: number
}

export interface Volume {
  name: string
  namespace: string
  size: string
  storage_class: string
  attached_to?: string
}
