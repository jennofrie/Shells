# UserLand Rootkit Testing Framework - Architecture Documentation

**Version:** 2.0.0
**Author:** JD Digital Systems
**Purpose:** Authorized Security Testing & Education

---

## Table of Contents

1. [System Overview](#system-overview)
2. [Architecture Principles](#architecture-principles)
3. [Component Architecture](#component-architecture)
4. [Data Flow](#data-flow)
5. [State Management](#state-management)
6. [Security Considerations](#security-considerations)
7. [Error Handling Strategy](#error-handling-strategy)
8. [Extensibility](#extensibility)

---

## System Overview

The UserLand Rootkit Testing Framework is a PowerShell-based penetration testing tool designed for authorized security research and educational purposes. Unlike traditional rootkits that operate stealthily, this framework operates in **test mode** with full transparency, providing security researchers with the ability to:

- Simulate rootkit behaviors in a controlled environment
- Track and analyze system manipulation techniques
- Understand evasion and persistence mechanisms
- Test defensive security measures

### Key Design Philosophy

1. **Transparency Over Stealth**: All operations are visible and logged
2. **Safety First**: Comprehensive rollback and undo capabilities
3. **Educational Focus**: Clear code flow and extensive documentation
4. **Error Resilience**: Robust error handling prevents system instability

---

## Architecture Principles

### 1. Modular Design

The system is organized into distinct functional modules:

```
┌─────────────────────────────────────────────────────────────┐
│                    UserLand Rootkit CLI                     │
├─────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │   UI Layer   │  │ Config Layer │  │  State Mgmt  │     │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘     │
│         │                  │                  │             │
│  ┌──────┴──────────────────┴──────────────────┴───────┐   │
│  │           Core Rootkit Functions Layer              │   │
│  ├─────────────────────────────────────────────────────┤   │
│  │  • Process Hiding    • Network Filtering            │   │
│  │  • Port Concealment  • Persistence Mechanisms       │   │
│  │  • Folder Hiding     • VM/Debugger Detection        │   │
│  └─────────────────────────────────────────────────────┘   │
│                           │                                 │
│  ┌────────────────────────┴──────────────────────────┐    │
│  │         Windows API & PowerShell Cmdlets           │    │
│  └────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────┘
```

### 2. State-Driven Architecture

Every action modifies the global state, which is tracked through:
- **Configuration State**: User-defined settings (IPs, ports, paths)
- **Operational State**: Active components (jobs, tasks, hidden resources)
- **Historical State**: Complete audit trail for rollback operations

### 3. Interactive CLI Pattern

The system uses a menu-driven interface with:
- Real-time feedback
- Color-coded status messages
- ASCII art branding
- Progressive disclosure of complexity

---

## Component Architecture

### Core Components

#### 1. **UI & Presentation Layer**

**Location:** Lines 46-149
**Responsibilities:**
- ASCII art banner rendering
- Color-coded console output
- Menu system presentation
- Status message formatting

**Key Functions:**
```powershell
Show-Banner()              # Displays ASCII art and session info
Write-ColorOutput()        # Color-coded console output
Write-StatusMessage()      # Formatted status notifications
Show-Menu()                # Interactive menu system
```

**Design Pattern:** Command Pattern with visual feedback

---

#### 2. **State Management System**

**Location:** Lines 18-44, 170-203
**Responsibilities:**
- Global configuration management
- State snapshot creation
- History tracking
- Rollback orchestration

**Data Structures:**
```powershell
$global:RootkitConfig = @{
    Version
    Author
    InitializedAt
    TestMode
    VerboseLogging
}

$global:RootkitState = @{
    HiddenProcesses        # Array of process names
    HiddenPorts           # Array of port numbers
    HiddenFolders         # Array of folder paths
    PersistenceEnabled    # Boolean
    MonitorJobId          # Background job ID
    ScheduledTaskCreated  # Boolean
    ConfiguredIP          # Network target IP
    ConfiguredPort        # Network target port
    StateHistory          # Array of snapshots
}
```

**Snapshot Structure:**
```powershell
@{
    Timestamp      # DateTime of action
    Action         # Description of action
    PreviousState  # Clone of state before action
    Changes        # Hashtable of specific changes
}
```

---

#### 3. **Configuration System**

**Location:** Lines 205-388
**Responsibilities:**
- Interactive user input collection
- Input validation
- Configuration persistence
- State snapshot integration

**Configuration Modules:**

##### Network Configuration
```
Input: IP Address, Port Number
Validation: Regex pattern matching
Output: Updated NetworkConfig state
```

##### Process Hiding Configuration
```
Input: Comma-separated process names
Processing: Trim and parse
Output: Updated HiddenProcesses array
```

##### Port Hiding Configuration
```
Input: Comma-separated port numbers
Validation: Numeric range check (1-65535)
Output: Updated HiddenPorts array
```

##### Folder Hiding Configuration
```
Input: Absolute folder path
Validation: Path existence check
Output: Updated HiddenFolders array + folder attributes modified
```

---

#### 4. **Core Rootkit Functions**

**Location:** Lines 390-617
**Responsibilities:**
- System manipulation
- Information filtering
- Persistence mechanisms
- Detection evasion

##### a) Folder Hiding (`Hide-Folder`, `Restore-FolderVisibility`)

**Mechanism:**
```powershell
$item.Attributes = 'Hidden,System'  # Hide
$item.Attributes = 'Normal'         # Restore
```

**Error Handling:** Try-catch with status reporting

##### b) Network Connection Filtering (`Get-NetworkConnections`)

**Algorithm:**
```
1. Retrieve all TCP connections (Established, Listen states)
2. Retrieve all UDP connections
3. Filter out connections matching hidden ports
4. Return combined filtered list
```

**Performance:** Uses `-ErrorAction SilentlyContinue` for fault tolerance

##### c) Process List Filtering (`Show-FilteredTaskList`)

**Algorithm:**
```
1. Get all running processes
2. Filter out processes in HiddenProcesses list
3. Sort by memory usage
4. Display top 30 processes in formatted table
```

**Display Format:**
- Process Name (35 chars)
- PID (10 chars)
- Memory in MB (15 chars)

##### d) Network Statistics Display (`Show-NetworkStatistics`)

**Features:**
- TCP/UDP protocol detection
- State information for TCP
- Local and remote address formatting
- Limited to 50 connections for readability

##### e) Persistence Mechanism (`Setup-PersistenceMechanism`)

**Implementation:**
```
Type: Windows Scheduled Task
Name: "SystemUpdate"
Trigger: At system startup
Principal: SYSTEM account with highest privileges
Action: PowerShell script execution with hidden window
```

**Components:**
- `New-ScheduledTaskAction`: Defines script execution
- `New-ScheduledTaskTrigger`: Startup trigger
- `New-ScheduledTaskPrincipal`: SYSTEM-level execution
- `Register-ScheduledTask`: Task registration

**Safety:** User provides script path, validates existence

##### f) Background Monitor (`Start-BackgroundMonitor`)

**Implementation:**
```
Type: PowerShell Background Job
Interval: 60 seconds
Monitoring:
  - Process CPU usage (>50%)
  - Process memory usage (>500MB)
```

**Architecture:**
```
Main Process
    │
    ├─> Start-Job (Background)
    │       └─> Monitoring Loop
    │               ├─> Get-Process
    │               ├─> Filter suspicious activity
    │               └─> Sleep 60s
    │
    └─> Store Job ID for cleanup
```

##### g) VM/Debugger Detection (`Invoke-VMDetection`)

**Detection Vectors:**

1. **Manufacturer Check**
   - Queries: `Win32_ComputerSystem.Manufacturer`
   - Indicators: Microsoft, VMware, VirtualBox, Xen, QEMU, innotek

2. **BIOS Analysis**
   - Queries: `Win32_BIOS.SerialNumber`
   - Indicators: VMware, VirtualBox, "0"

3. **Video Controller**
   - Queries: `Win32_VideoController.Name`
   - Indicators: VMware, VirtualBox, Hyper-V, QXL

4. **Process Detection**
   - Searches: vmtoolsd, vboxservice, vboxtray
   - Method: Get-Process with name matching

5. **Debugger Detection**
   - Windows API: `kernel32.dll::IsDebuggerPresent()`
   - P/Invoke: Custom C# type definition
   - Error Handling: Type caching for repeated calls

---

#### 5. **Rollback System**

**Location:** Lines 170-203
**Mechanism:** State snapshot restoration

**Rollback Logic:**
```
1. Check if state history exists
2. Retrieve last snapshot
3. Analyze action type
4. Execute reverse operations:
   - Persistence → Remove scheduled task
   - Monitor → Stop background job
   - Process/Port → Restore previous list
   - Folder → Restore visibility
5. Remove snapshot from history
```

**Pattern Matching:**
```powershell
switch -Wildcard ($lastSnapshot.Action) {
    "*Persistence*" { Remove-PersistenceMechanism }
    "*Monitor*"     { Stop-BackgroundMonitor }
    "*Process*"     { Restore process list }
    "*Port*"        { Restore port list }
    "*Folder*"      { Restore folder visibility }
}
```

---

#### 6. **Cleanup & Reset System**

**Location:** Lines 618-665
**Responsibilities:**
- Complete system restoration
- State reset
- Resource cleanup

**Cleanup Sequence:**
```
1. User confirmation (y/N)
2. Remove scheduled task
3. Stop background jobs
4. Restore all hidden folders
5. Clear all configuration arrays
6. Reset state to defaults
7. Clear history
```

**Safety Features:**
- Requires explicit user confirmation
- Individual error handling per cleanup step
- Success/failure reporting

---

## Data Flow

### Startup Flow

```
┌─────────────────┐
│  Script Launch  │
│                 │
│  Privileges?    │
└────────┬────────┘
         │
         ├─> Admin? → Continue
         │
         └─> Not Admin? → Warning + Continue (limited features)
         │
         ▼
┌─────────────────┐
│ Initialize      │
│ Global State    │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Show Banner    │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Main Menu Loop │
└─────────────────┘
```

### Configuration Flow

```
User Input → Validation → State Update → Snapshot Save → Confirmation
     │            │              │              │              │
     │            ├─> Invalid    │              │              │
     │            │   ├─> Error  │              │              │
     │            │   └─> Retry  │              │              │
     │            │              │              │              │
     └────────────┴──────────────┴──────────────┴──────────────┘
                                                                │
                                                                ▼
                                                         Return to Menu
```

### Rollback Flow

```
User Requests Rollback
         │
         ▼
Check History Exists?
         │
         ├─> No  → Warning → Return
         │
         └─> Yes → Continue
                      │
                      ▼
              Get Last Snapshot
                      │
                      ▼
              Identify Action Type
                      │
                      ├─> Persistence → Remove Task
                      ├─> Monitor → Stop Job
                      ├─> Process → Restore List
                      ├─> Port → Restore List
                      └─> Folder → Restore Visibility
                              │
                              ▼
                      Remove Snapshot
                              │
                              ▼
                       Success Message
```

---

## State Management

### State Lifecycle

```
┌──────────────────────────────────────────────────────────┐
│  State Initialization (Script Start)                     │
│  - Empty arrays                                          │
│  - Null configurations                                   │
│  - Timestamp recorded                                    │
└────────────────┬─────────────────────────────────────────┘
                 │
                 ▼
┌──────────────────────────────────────────────────────────┐
│  State Modification (User Actions)                       │
│  - Configuration updates                                 │
│  - Array additions                                       │
│  - Boolean flags set                                     │
│  - Snapshot created                                      │
└────────────────┬─────────────────────────────────────────┘
                 │
                 ▼
┌──────────────────────────────────────────────────────────┐
│  State Queries (Display/Operations)                      │
│  - Read configuration                                    │
│  - Filter based on hidden lists                          │
│  - Check operational flags                               │
└────────────────┬─────────────────────────────────────────┘
                 │
                 ▼
┌──────────────────────────────────────────────────────────┐
│  State Rollback (Undo Operation)                         │
│  - Retrieve snapshot                                     │
│  - Reverse changes                                       │
│  - Remove snapshot                                       │
└────────────────┬─────────────────────────────────────────┘
                 │
                 ▼
┌──────────────────────────────────────────────────────────┐
│  State Cleanup (Exit/Reset)                              │
│  - Stop active jobs                                      │
│  - Remove persistence                                    │
│  - Restore visibility                                    │
│  - Clear all data                                        │
└──────────────────────────────────────────────────────────┘
```

### State Persistence

**Note:** State is **not persisted** across sessions. This is by design for security and testing purposes.

- State exists only in memory during script execution
- State is lost when script terminates
- Persistence mechanisms (scheduled tasks) survive but operate independently

---

## Security Considerations

### Defensive Mechanisms

1. **Administrator Privilege Check**
   - Detects non-admin execution
   - Warns user about limited functionality
   - Continues operation (degraded mode)

2. **Path Validation**
   - Verifies folder existence before hiding
   - Validates script paths before persistence setup
   - Prevents accidental system damage

3. **Input Sanitization**
   - IP address regex validation
   - Port range validation (1-65535)
   - Process name trimming
   - Comma-separated parsing

4. **Explicit User Confirmation**
   - Required for cleanup operations
   - Required for persistence setup
   - Prevents accidental destructive actions

5. **Error Isolation**
   - Try-catch blocks around all system operations
   - Individual error handling per function
   - Graceful degradation on failure

### Offensive Capabilities (For Testing)

1. **Process Hiding Simulation**
   - Filters process list display
   - Does NOT terminate or hide actual processes
   - Educational demonstration only

2. **Network Port Concealment**
   - Filters network statistics display
   - Does NOT close or block ports
   - Traffic remains active

3. **Folder Hiding**
   - Sets Windows Hidden+System attributes
   - Reversible via rollback
   - Does NOT encrypt or delete

4. **Persistence Mechanism**
   - Creates scheduled task
   - User-controlled script path
   - Removable via cleanup

5. **VM/Debugger Detection**
   - Passive detection only
   - Does NOT exit or terminate
   - Informational feedback

---

## Error Handling Strategy

### Error Handling Hierarchy

```
┌─────────────────────────────────────────────────────────┐
│  Level 1: Function-Level Error Handling                │
│  - Try-Catch blocks in each function                   │
│  - Specific error messages                             │
│  - Status reporting via Write-StatusMessage            │
└────────────────┬────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────────────────────┐
│  Level 2: Menu Loop Error Handling                     │
│  - Catch unexpected errors in main loop                │
│  - Display error + stack trace                         │
│  - Allow user to continue                              │
└────────────────┬────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────────────────────┐
│  Level 3: Global Error Handling                        │
│  - Try-Catch around entire CLI initialization          │
│  - Fatal error reporting                               │
│  - Finally block for cleanup                           │
└─────────────────────────────────────────────────────────┘
```

### Error Categories & Responses

| Error Type | Handler | Response | Recovery |
|------------|---------|----------|----------|
| Invalid Input | Input validation | Warning message | Prompt retry |
| File Not Found | Path validation | Error message | Return to menu |
| Permission Denied | Try-catch | Error + suggestion | Continue |
| API Failure | SilentlyContinue | Warning | Partial results |
| Job Failure | Job state check | Error + cleanup | Remove job |
| Task Failure | Task query | Error + rollback | Remove task |

---

## Extensibility

### Adding New Features

The architecture supports extension through:

1. **New Menu Items**
   ```powershell
   # Add to Show-Menu()
   Write-ColorOutput "  [14] New Feature" "White"

   # Add to switch statement in Start-RootkitCLI()
   "14" { Invoke-NewFeature }
   ```

2. **New Configuration Options**
   ```powershell
   # Add to $global:RootkitState
   NewConfiguration = $null

   # Create configuration function
   function Set-NewConfiguration { ... }
   ```

3. **New Detection Methods**
   ```powershell
   # Add to Invoke-VMDetection()
   $newIndicators = Test-NewDetectionMethod
   $indicators += $newIndicators
   ```

4. **New Rollback Handlers**
   ```powershell
   # Add case to Invoke-Rollback()
   "*NewFeature*" {
       Undo-NewFeature
   }
   ```

### Plugin Architecture Potential

Future versions could support:
- External PowerShell module loading
- JSON-based configuration files
- Custom detection signatures
- User-defined filters

---

## Performance Considerations

### Optimization Strategies

1. **Lazy Loading**
   - Functions loaded only when called
   - Background jobs created on-demand

2. **Result Limiting**
   - Process list limited to top 30
   - Network connections limited to 50
   - Prevents UI overflow

3. **Caching**
   - WMI queries executed once per check
   - P/Invoke types defined once
   - State stored in memory

4. **Asynchronous Operations**
   - Background monitoring via PowerShell jobs
   - Non-blocking user interface

### Resource Management

- **Memory**: State history grows unbounded (potential optimization target)
- **CPU**: Minimal impact (polling-based monitoring)
- **I/O**: File operations only for folder hiding
- **Network**: No network traffic generated

---

## Testing Methodology

### Recommended Test Cases

1. **Configuration Testing**
   - Valid/invalid IP addresses
   - Valid/invalid port numbers
   - Existing/non-existing paths
   - Empty inputs

2. **State Management Testing**
   - Multiple configuration changes
   - Rollback after each operation
   - Complete cleanup verification

3. **Privilege Testing**
   - Run as admin
   - Run as standard user
   - Verify feature degradation

4. **Error Resilience Testing**
   - Invalid menu selections
   - Concurrent job creation
   - Rapid state changes
   - Manual task deletion

5. **Detection Testing**
   - Run on physical hardware
   - Run on various VMs (VMware, VirtualBox, Hyper-V)
   - Run with debugger attached
   - Run without debugger

---

## Compliance & Legal Notice

### Authorized Use Only

This tool is designed for:
- ✅ Authorized penetration testing engagements
- ✅ Security research in controlled environments
- ✅ Educational purposes (cybersecurity training)
- ✅ Red team exercises with proper authorization
- ✅ Personal testing on owned systems

This tool must NOT be used for:
- ❌ Unauthorized access to systems
- ❌ Malicious persistence on production systems
- ❌ Circumventing security controls without permission
- ❌ Any illegal activities

---

## Future Enhancements

### Roadmap (Potential)

1. **Version 2.1**
   - Export state to JSON
   - Import configuration from file
   - Enhanced logging to file

2. **Version 2.2**
   - Registry manipulation simulation
   - Service hiding demonstration
   - Driver-level detection evasion (simulation)

3. **Version 2.3**
   - Network traffic filtering simulation
   - DNS manipulation demonstration
   - API hooking concepts (educational)

4. **Version 3.0**
   - GUI interface (WPF/WinForms)
   - Report generation
   - Integration with SIEM systems

---

## Credits

**Developed by:** JD Digital Systems
**Framework Version:** 2.0.0
**Architecture Version:** 1.0
**Last Updated:** 2025-12-28

---

## References

- Windows Scheduled Tasks API Documentation
- PowerShell Background Jobs Documentation
- Windows Management Instrumentation (WMI) Reference
- Windows Internals (Russinovich, Solomon, Ionescu)
- The Rootkit Arsenal (Blunden)
- Practical Malware Analysis (Sikorski, Honig)

---

**End of Architecture Documentation**
