import { useParams } from 'react-router-dom'
import { useState, useEffect } from 'react'
import { getVm } from '@/services/api'
import VmConsole from '@/components/VmConsole'
import MetricsChart from '@/components/MetricsChart'
import type { VirtualMachine } from '@/types'

export default function VmDetail() {
  const { id } = useParams<{ id: string }>()
  const [vm, setVm] = useState<VirtualMachine | null>(null)
  const [loading, setLoading] = useState(true)
  const [activeTab, setActiveTab] = useState('overview')

  useEffect(() => {
    if (id) {
      fetchVm(id)
    }
  }, [id])

  const fetchVm = async (vmId: string) => {
    try {
      const data = await getVm(vmId)
      setVm(data)
    } catch (error) {
      console.error('Failed to fetch VM:', error)
    } finally {
      setLoading(false)
    }
  }

  if (loading) {
    return <div className="text-white">Loading...</div>
  }

  if (!vm) {
    return <div className="text-white">VM not found</div>
  }

  const tabs = [
    { id: 'overview', name: 'Overview' },
    { id: 'console', name: 'Console' },
    { id: 'metrics', name: 'Metrics' },
    { id: 'network', name: 'Network' },
    { id: 'storage', name: 'Storage' },
  ]

  return (
    <div>
      <h2 className="text-3xl font-bold text-white mb-8">{vm.name}</h2>

      <div className="mb-6">
        <div className="flex gap-4 border-b border-slate-700">
          {tabs.map((tab) => (
            <button
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              className={`px-4 py-2 font-medium transition-colors ${
                activeTab === tab.id
                  ? 'text-primary-400 border-b-2 border-primary-400'
                  : 'text-slate-400 hover:text-white'
              }`}
            >
              {tab.name}
            </button>
          ))}
        </div>
      </div>

      {activeTab === 'overview' && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
            <h3 className="text-lg font-semibold text-white mb-4">Details</h3>
            <dl className="space-y-3">
              <div className="flex justify-between">
                <dt className="text-slate-400">Status</dt>
                <dd className="text-white capitalize">{vm.status}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Namespace</dt>
                <dd className="text-white">{vm.namespace}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">CPU</dt>
                <dd className="text-white">{vm.cpu} cores</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Memory</dt>
                <dd className="text-white">{vm.memory}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Disk</dt>
                <dd className="text-white">{vm.disk}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">IP Address</dt>
                <dd className="text-white">{vm.ip_address || '-'}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Node</dt>
                <dd className="text-white">{vm.node || '-'}</dd>
              </div>
            </dl>
          </div>
        </div>
      )}

      {activeTab === 'console' && id && (
        <VmConsole vmId={id} />
      )}

      {activeTab === 'metrics' && (
        <div className="space-y-6">
          <MetricsChart
            data={[
              { timestamp: '10:00', cpu: 45, memory: 60 },
              { timestamp: '10:05', cpu: 52, memory: 62 },
              { timestamp: '10:10', cpu: 48, memory: 61 },
              { timestamp: '10:15', cpu: 55, memory: 65 },
              { timestamp: '10:20', cpu: 50, memory: 63 },
            ]}
            title="Resource Usage"
          />
        </div>
      )}
    </div>
  )
}
