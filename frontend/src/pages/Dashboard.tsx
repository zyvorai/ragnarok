import { Server, Activity, HardDrive, Network } from 'lucide-react'

export default function Dashboard() {
  const stats = [
    { name: 'Total VMs', value: '15', icon: Server, color: 'bg-blue-500' },
    { name: 'Running', value: '12', icon: Activity, color: 'bg-green-500' },
    { name: 'Storage Used', value: '1.2 TB', icon: HardDrive, color: 'bg-purple-500' },
    { name: 'Networks', value: '8', icon: Network, color: 'bg-orange-500' },
  ]

  return (
    <div>
      <h2 className="text-3xl font-bold text-white mb-8">Dashboard</h2>

      {/* Stats Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
        {stats.map((stat) => {
          const Icon = stat.icon
          return (
            <div key={stat.name} className="bg-slate-800 rounded-lg p-6 border border-slate-700">
              <div className="flex items-center justify-between">
                <div>
                  <p className="text-slate-400 text-sm">{stat.name}</p>
                  <p className="text-3xl font-bold text-white mt-2">{stat.value}</p>
                </div>
                <div className={`${stat.color} p-3 rounded-lg`}>
                  <Icon className="h-6 w-6 text-white" />
                </div>
              </div>
            </div>
          )
        })}
      </div>

      {/* Recent Activity */}
      <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
        <h3 className="text-xl font-semibold text-white mb-4">Recent Activity</h3>
        <div className="space-y-3">
          <div className="flex items-center gap-3 p-3 bg-slate-700/50 rounded">
            <div className="h-2 w-2 bg-green-500 rounded-full"></div>
            <span className="text-slate-300">VM "ubuntu-dev" started</span>
            <span className="text-slate-500 text-sm ml-auto">2 minutes ago</span>
          </div>
          <div className="flex items-center gap-3 p-3 bg-slate-700/50 rounded">
            <div className="h-2 w-2 bg-blue-500 rounded-full"></div>
            <span className="text-slate-300">New VM "web-server" created</span>
            <span className="text-slate-500 text-sm ml-auto">15 minutes ago</span>
          </div>
          <div className="flex items-center gap-3 p-3 bg-slate-700/50 rounded">
            <div className="h-2 w-2 bg-orange-500 rounded-full"></div>
            <span className="text-slate-300">Snapshot created for "database-1"</span>
            <span className="text-slate-500 text-sm ml-auto">1 hour ago</span>
          </div>
        </div>
      </div>
    </div>
  )
}
