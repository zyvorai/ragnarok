import { useEffect, useRef, useState } from 'react'
import { Terminal } from 'xterm'
import { FitAddon } from 'xterm-addon-fit'
import { WebLinksAddon } from 'xterm-addon-web-links'
import 'xterm/css/xterm.css'

interface VmConsoleProps {
  vmId: string
}

export default function VmConsole({ vmId }: VmConsoleProps) {
  const terminalRef = useRef<HTMLDivElement>(null)
  const [terminal, setTerminal] = useState<Terminal | null>(null)
  const [ws, setWs] = useState<WebSocket | null>(null)
  const [connected, setConnected] = useState(false)

  useEffect(() => {
    if (!terminalRef.current) return

    // Create terminal
    const term = new Terminal({
      cursorBlink: true,
      fontSize: 14,
      fontFamily: 'Menlo, Monaco, "Courier New", monospace',
      theme: {
        background: '#1e293b',
        foreground: '#e2e8f0',
        cursor: '#60a5fa',
      },
    })

    const fitAddon = new FitAddon()
    const webLinksAddon = new WebLinksAddon()

    term.loadAddon(fitAddon)
    term.loadAddon(webLinksAddon)

    term.open(terminalRef.current)
    fitAddon.fit()

    setTerminal(term)

    // Handle window resize
    const handleResize = () => {
      fitAddon.fit()
    }
    window.addEventListener('resize', handleResize)

    // Cleanup
    return () => {
      window.removeEventListener('resize', handleResize)
      term.dispose()
    }
  }, [])

  useEffect(() => {
    if (!terminal) return

    // Connect to WebSocket
    const wsUrl = `${import.meta.env.VITE_WS_URL || 'ws://localhost:8080'}/api/v1/vms/${vmId}/console`

    const websocket = new WebSocket(wsUrl)

    websocket.onopen = () => {
      setConnected(true)
      terminal.writeln('Connected to VM console')
      terminal.writeln('')
    }

    websocket.onmessage = (event) => {
      terminal.write(event.data)
    }

    websocket.onerror = (error) => {
      terminal.writeln('\r\nWebSocket error occurred')
      setConnected(false)
    }

    websocket.onclose = () => {
      terminal.writeln('\r\nConnection closed')
      setConnected(false)
    }

    // Send terminal input to WebSocket
    const disposable = terminal.onData((data) => {
      if (websocket.readyState === WebSocket.OPEN) {
        websocket.send(data)
      }
    })

    setWs(websocket)

    return () => {
      disposable.dispose()
      websocket.close()
    }
  }, [terminal, vmId])

  return (
    <div className="bg-slate-800 rounded-lg border border-slate-700 overflow-hidden">
      <div className="bg-slate-700/50 px-4 py-2 flex items-center justify-between border-b border-slate-600">
        <div className="flex items-center gap-2">
          <span className="text-white font-medium">Console</span>
          <span className={`h-2 w-2 rounded-full ${connected ? 'bg-green-500' : 'bg-red-500'}`} />
          <span className="text-xs text-slate-400">
            {connected ? 'Connected' : 'Disconnected'}
          </span>
        </div>
      </div>
      <div ref={terminalRef} className="p-4" style={{ height: '500px' }} />
    </div>
  )
}
