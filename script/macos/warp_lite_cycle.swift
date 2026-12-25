import AppKit
import Network

// Observe genuine system transitions without changing power or network settings.
let center = NSWorkspace.shared.notificationCenter
let monitor = NWPathMonitor()
var sleeping = false
var woke = false
var online = false
var disconnected = false
var reconnected = false

func report(_ event: String) {
    print(event)
    fflush(stdout)
    if woke && reconnected {
        exit(0)
    }
}

center.addObserver(forName: NSWorkspace.willSleepNotification, object: nil, queue: .main) { _ in
    sleeping = true
    report("Observed sleep")
}
center.addObserver(forName: NSWorkspace.didWakeNotification, object: nil, queue: .main) { _ in
    if sleeping {
        woke = true
        report("Observed wake")
    }
}
monitor.pathUpdateHandler = { path in
    if path.status == .satisfied {
        if disconnected {
            reconnected = true
            report("Observed reconnection")
        } else if !online {
            online = true
            report("Network ready, observing system transitions")
        }
    } else if online && path.status == .unsatisfied {
        disconnected = true
        report("Observed disconnection")
    }
}
monitor.start(queue: .main)
RunLoop.main.run()
