import { useState, useEffect } from 'react'
import { Link } from 'react-router-dom'
import { Play, Square, MoreVertical } from 'lucide-react'
import { getVms } from '@/services/api'
import type { VirtualMachine } from '@/types'

export default function VmList() {
  const [vms, setVms] = useState<VirtualMachine[]>([])
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    fetchVms()
  }, [])

  const fetchVms = async () => {
    try {
      const data = await getVms()
      setVms(data.vms)
    } catch (error) {
      console.error('Failed to fetch VMs:', error)
    } finally {
      setLoading(false)
    }
  }

  const getStatusColor = (status: string) => {
    switch (status.toLowerCase()) {
      case 'running':
        return 'bg-green-500'
      case 'stopped':
        return 'bg-slate-500'
      case 'starting':
        return 'bg-blue-500'
      case 'failed':
        return 'bg-red-500'
      default:
        return 'bg-slate-500'
    }
  }

  if (loading) {
    return <div className="text-white">Loading...</div>
  }

  return (
    <div>
      <div className="flex items-center justify-between mb-8">
        <h2 className="text-3xl font-bold text-white">Virtual Machines</h2>
        <Link
          to="/vms/create"
          className="px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 transition-colors"
        >
          Create VM
        </Link>
      </div>

      <div className="bg-slate-800 rounded-lg border border-slate-700 overflow-hidden">
        <table className="w-full">
          <thead className="bg-slate-700/50">
            <tr>
              <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                Name
              </th>
              <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                Status
              </th>
              <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                CPU
              </th>
              <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                Memory
              </th>
              <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                IP Address
              </th>
              <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                Actions
              </th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-700">
            {vms.map((vm) => (
              <tr key={vm.id} className="hover:bg-slate-700/30 transition-colors">
                <td className="px-6 py-4 whitespace-nowrap">
                  <Link to={`/vms/${vm.id}`} className="text-primary-400 hover:text-primary-300">
                    {vm.name}
                  </Link>
                </td>
                <td className="px-6 py-4 whitespace-nowrap">
                  <span className="flex items-center gap-2">
                    <span className={`h-2 w-2 rounded-full ${getStatusColor(vm.status)}`}></span>
                    <span className="text-slate-300 capitalize">{vm.status}</span>
                  </span>
                </td>
                <td className="px-6 py-4 whitespace-nowrap text-slate-300">{vm.cpu} cores</td>
                <td className="px-6 py-4 whitespace-nowrap text-slate-300">{vm.memory}</td>
                <td className="px-6 py-4 whitespace-nowrap text-slate-300">
                  {vm.ip_address || '-'}
                </td>
                <td className="px-6 py-4 whitespace-nowrap">
                  <div className="flex items-center gap-2">
                    <button className="p-2 text-slate-300 hover:text-white hover:bg-slate-600 rounded transition-colors">
                      <Play className="h-4 w-4" />
                    </button>
                    <button className="p-2 text-slate-300 hover:text-white hover:bg-slate-600 rounded transition-colors">
                      <Square className="h-4 w-4" />
                    </button>
                    <button className="p-2 text-slate-300 hover:text-white hover:bg-slate-600 rounded transition-colors">
                      <MoreVertical className="h-4 w-4" />
                    </button>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  )
}
