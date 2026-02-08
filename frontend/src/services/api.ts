import axios from 'axios'
import type { VirtualMachine, VmListResponse } from '@/types'

const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:8080'

const api = axios.create({
  baseURL: `${API_URL}/api/v1`,
  headers: {
    'Content-Type': 'application/json',
  },
})

// VMs
export const getVms = async (): Promise<VmListResponse> => {
  const response = await api.get('/vms')
  return response.data
}

export const getVm = async (id: string): Promise<VirtualMachine> => {
  const response = await api.get(`/vms/${id}`)
  return response.data
}

export const createVm = async (data: any): Promise<VirtualMachine> => {
  const response = await api.post('/vms', data)
  return response.data
}

export const startVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${id}/start`)
}

export const stopVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${id}/stop`)
}

export const deleteVm = async (id: string): Promise<void> => {
  await api.delete(`/vms/${id}`)
}
