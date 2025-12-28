# UserLand Rootkit Testing Framework

<div align="center">

```
██╗   ██╗███████╗███████╗██████╗ ██╗      █████╗ ███╗   ██╗██████╗
██║   ██║██╔════╝██╔════╝██╔══██╗██║     ██╔══██╗████╗  ██║██╔══██╗
██║   ██║███████╗█████╗  ██████╔╝██║     ███████║██╔██╗ ██║██║  ██║
██║   ██║╚════██║██╔══╝  ██╔══██╗██║     ██╔══██║██║╚██╗██║██║  ██║
╚██████╔╝███████║███████╗██║  ██║███████╗██║  ██║██║ ╚████║██████╔╝
 ╚═════╝ ╚══════╝╚══════╝╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝╚═╝  ╚═══╝╚═════╝

     ██████╗  ██████╗  ██████╗ ████████╗██╗  ██╗██╗████████╗
     ██╔══██╗██╔═══██╗██╔═══██╗╚══██╔══╝██║ ██╔╝██║╚══██╔══╝
     ██████╔╝██║   ██║██║   ██║   ██║   █████╔╝ ██║   ██║
     ██╔══██╗██║   ██║██║   ██║   ██║   ██╔═██╗ ██║   ██║
     ██║  ██║╚██████╔╝╚██████╔╝   ██║   ██║  ██╗██║   ██║
     ╚═╝  ╚═╝ ╚═════╝  ╚═════╝    ╚═╝   ╚═╝  ╚═╝╚═╝   ╚═╝
```

**Version 2.0.0**

*An Interactive CLI Framework for Penetration Testing & Security Research*

**⚠️ FOR AUTHORIZED SECURITY TESTING ONLY ⚠️**

[![PowerShell](https://img.shields.io/badge/PowerShell-5.1%2B-blue.svg)](https://github.com/PowerShell/PowerShell)
[![License](https://img.shields.io/badge/License-Educational-green.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows-lightgrey.svg)](https://www.microsoft.com/windows)
[![Developed by](https://img.shields.io/badge/Developed%20by-JD%20Digital%20Systems-orange.svg)](#credits)

</div>

---

## 📋 Table of Contents

- [Overview](#overview)
- [Features](#features)
- [Prerequisites](#prerequisites)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [Usage Guide](#usage-guide)
- [Architecture](#architecture)
- [Security & Legal](#security--legal)
- [Troubleshooting](#troubleshooting)
- [FAQ](#faq)
- [Contributing](#contributing)
- [Credits](#credits)
- [License](#license)

---

## 🎯 Overview

The **UserLand Rootkit Testing Framework** is a comprehensive, educational penetration testing tool designed for security researchers, red teamers, and cybersecurity students. Unlike traditional rootkits that operate stealthily, this framework runs in **transparent test mode**, providing full visibility into rootkit behaviors and techniques.

### What Makes This Different?

✅ **Educational Focus** - Learn rootkit techniques in a safe, controlled environment
✅ **Full Transparency** - All operations are visible and logged (test mode)
✅ **Interactive CLI** - User-friendly menu system with color-coded feedback
✅ **Rollback Capable** - Undo any action with comprehensive state management
✅ **Error Resilient** - Three-tier error handling prevents system instability
✅ **Professionally Documented** - Complete architecture and usage documentation

### Use Cases

- 🎓 **Cybersecurity Education** - Teaching rootkit concepts and detection
- 🔴 **Red Team Exercises** - Simulating advanced persistent threats
- 🛡️ **Blue Team Training** - Understanding attacker techniques for better defense
- 🔬 **Security Research** - Analyzing persistence mechanisms and evasion techniques
- 🧪 **Penetration Testing** - Authorized security assessments

---

## ✨ Features

### Core Capabilities

#### 🎨 Interactive CLI Interface
- Beautiful ASCII art branding
- Color-coded console output (Cyan/Green/Yellow/Red/Magenta)
- 14 distinct menu options
- Timestamp-based logging
- Real-time status feedback

#### ⚙️ Dynamic Configuration System
- **Network Settings**: Manual IP and port configuration with validation
- **Process Hiding**: User-defined process filters
- **Port Hiding**: Configurable port concealment
- **Folder Hiding**: Path-based folder attribute modification

#### 🔄 State Management & Rollback
- Comprehensive state tracking across all operations
- Automatic state snapshots before each action
- One-level undo/rollback capability
- Complete state history viewer
- Full system reset and cleanup

#### 🛡️ Rootkit Simulation Functions
- **Process List Filtering** - Hide specified processes from task lists
- **Network Port Concealment** - Filter network statistics by port
- **Folder Hiding** - Set Hidden+System attributes on directories
- **Persistence Mechanisms** - Scheduled task creation for startup execution
- **Background Monitoring** - Asynchronous system monitoring jobs

#### 🔍 Detection & Analysis
- **VM Detection** - Identifies virtual machine environments:
  - Manufacturer detection (VMware, VirtualBox, Hyper-V, Xen, QEMU)
  - BIOS analysis
  - Video controller inspection
  - VM-specific process detection
- **Debugger Detection** - Identifies attached debuggers using Windows API
- **Network Analysis** - Filtered network connection statistics
- **Process Analysis** - Memory-sorted process listings

#### 🚨 Error Handling & Safety
- Three-tier error handling architecture
- Function-level try-catch blocks
- Graceful degradation on failures
- Input validation for all user inputs
- Explicit confirmation for destructive operations

---

## 📋 Prerequisites

### System Requirements

| Requirement | Specification |
|------------|---------------|
| **Operating System** | Windows 10/11 or Windows Server 2016+ |
| **PowerShell Version** | 5.1 or higher |
| **Privileges** | Administrator rights (required for full functionality) |
| **Execution Policy** | Bypass or RemoteSigned (handled automatically by script) |
| **.NET Framework** | 4.5+ (for P/Invoke operations) |

### Recommended Environment

- **Testing VM**: Run in a virtual machine for maximum safety
- **Isolated Network**: Use an isolated test network
- **Snapshot Capability**: VM snapshots for easy rollback
- **Authorization**: Written permission for penetration testing engagements

---

## 🚀 Installation

### Method 1: Git Clone

```powershell
# Clone the repository
git clone https://github.com/jddigitalsystems/userland-rootkit.git
cd userland-rootkit

# Verify file integrity
Get-FileHash UserLand-Rootkit.ps1 -Algorithm SHA256
```

### Method 2: Direct Download

1. Download `UserLand-Rootkit.ps1` from the repository
2. Save to a secure location (e.g., `C:\PenTest\`)
3. Verify file hash matches repository documentation

### Method 3: Manual Setup

```powershell
# Create directory
New-Item -Path "C:\PenTest\UserLand" -ItemType Directory -Force

# Download script (example using Invoke-WebRequest)
Invoke-WebRequest -Uri "https://raw.githubusercontent.com/jddigitalsystems/userland-rootkit/main/UserLand-Rootkit.ps1" `
                  -OutFile "C:\PenTest\UserLand\UserLand-Rootkit.ps1"

# Navigate to directory
cd C:\PenTest\UserLand
```

---

## ⚡ Quick Start

### Basic Execution

```powershell
# Open PowerShell as Administrator (Right-click → Run as Administrator)

# Navigate to script directory
cd C:\PenTest\UserLand

# Execute the framework
.\UserLand-Rootkit.ps1
```

### First-Time Setup Workflow

1. **Launch Script** → ASCII banner displays
2. **Review Menu** → 14 options presented
3. **Configure Network** → Option 1: Set IP (e.g., 192.168.1.100) and Port (e.g., 4444)
4. **Configure Hiding** → Option 2/3/4: Set processes/ports/folders to hide
5. **View Configuration** → Option 6: Verify settings
6. **Test Features** → Options 7-10: Test filtering and detection
7. **Cleanup** → Option 13: Complete system reset before exit

### Example Session

```
╔════════════════════════════════════════════════════════════════════╗
║           Userland Rootkit Testing Framework v2.0.0                ║
║              Developed by JD Digital Systems                       ║
║                                                                    ║
║         ⚠️  FOR AUTHORIZED SECURITY TESTING ONLY ⚠️                ║
╚════════════════════════════════════════════════════════════════════╝

    [*] Session Started: 2025-12-28 14:30:45
    [*] Running in TEST MODE (No Stealth)
    [*] Full visibility enabled for code flow analysis

╔══════════════════════════════════════════════════════════════╗
║                      MAIN MENU                               ║
╚══════════════════════════════════════════════════════════════╝

  [1]  Configure Network Settings (IP/Port)
  [2]  Configure Process Hiding
  [3]  Configure Port Hiding
  ...
  [0]  Exit

  Enter selection: 1

  Enter Target IP Address: 192.168.1.100
[14:30:52] [✓] IP configured: 192.168.1.100
  Enter Target Port (1-65535): 4444
[14:30:57] [✓] Port configured: 4444
[14:30:57] [✓] Network configuration completed
```

---

## 📖 Usage Guide

### Menu Options Reference

| Option | Feature | Description | Requires Admin |
|--------|---------|-------------|----------------|
| **1** | Network Configuration | Set target IP and port with validation | No |
| **2** | Process Hiding Config | Define processes to filter from lists | No |
| **3** | Port Hiding Config | Define ports to filter from statistics | No |
| **4** | Folder Hiding Config | Hide folders using system attributes | Yes |
| **5** | Persistence Setup | Create scheduled task for startup execution | Yes |
| **6** | Show Configuration | Display all current settings | No |
| **7** | Filtered Task List | Show process list with filters applied | No |
| **8** | Network Statistics | Show network connections (filtered) | No |
| **9** | Background Monitor | Start asynchronous system monitoring | No |
| **10** | VM/Debugger Detection | Detect virtual machines and debuggers | No |
| **11** | State History | View all actions taken in session | No |
| **12** | Rollback Last Action | Undo the most recent operation | Yes* |
| **13** | Complete Cleanup | Reset all configurations and remove artifacts | Yes |
| **0** | Exit | Gracefully exit the framework | No |

*\* Depends on what action is being rolled back*

---

### Detailed Feature Usage

#### 1️⃣ Network Configuration

**Purpose:** Set target IP and port for network-related operations.

```
Step 1: Select option [1]
Step 2: Enter IP address (e.g., 192.168.1.100)
        - Validated via regex: ^\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}$
Step 3: Enter port number (e.g., 4444)
        - Validated: Must be 1-65535
Step 4: Configuration saved to state
```

**Example:**
```
Enter Target IP Address: 10.0.0.50
[✓] IP configured: 10.0.0.50
Enter Target Port (1-65535): 8080
[✓] Port configured: 8080
[✓] Network configuration completed
```

---

#### 2️⃣ Process Hiding Configuration

**Purpose:** Define which processes should be filtered from task lists.

```
Step 1: Select option [2]
Step 2: Enter comma-separated process names
        Example: powershell,cmd,svchost,explorer
Step 3: Names are trimmed and stored
Step 4: Confirmation displayed
```

**Example:**
```
Enter process names to hide (comma-separated): notepad,calc,chrome
[✓] Configured to hide 3 process(es)
[ℹ]   - notepad
[ℹ]   - calc
[ℹ]   - chrome
```

**Effect:** When you select option [7] (Filtered Task List), these processes won't appear.

---

#### 3️⃣ Port Hiding Configuration

**Purpose:** Define which ports should be filtered from network statistics.

```
Step 1: Select option [3]
Step 2: Enter comma-separated port numbers
        Example: 80,443,4444,8080
Step 3: Numbers validated and stored
Step 4: Confirmation displayed
```

**Example:**
```
Enter ports to hide (comma-separated, e.g., 80,443,4444): 22,3389,5900
[✓] Configured to hide 3 port(s)
[ℹ]   - Port 22
[ℹ]   - Port 3389
[ℹ]   - Port 5900
```

**Effect:** When you select option [8] (Network Statistics), connections on these ports won't appear.

---

#### 4️⃣ Folder Hiding

**Purpose:** Hide folders using Windows Hidden+System attributes.

```
Step 1: Select option [4]
Step 2: Enter full path to folder
        Example: C:\PenTest\Payloads
Step 3: Path existence validated
Step 4: Attributes set to Hidden,System
Step 5: State snapshot created
```

**Example:**
```
Enter folder path to hide: C:\TestFolder
[ℹ] Attempting to hide folder: C:\TestFolder
[✓] Folder hidden successfully
```

**Reversal:** Use option [12] (Rollback) or option [13] (Complete Cleanup) to restore visibility.

---

#### 5️⃣ Persistence Mechanism

**Purpose:** Create a scheduled task that executes a script at system startup.

```
Step 1: Select option [5]
Step 2: Enter path to PowerShell script
        Example: C:\PenTest\payload.ps1
Step 3: Path validated
Step 4: Scheduled task created:
        - Name: "SystemUpdate"
        - Trigger: At startup
        - Principal: SYSTEM account
        - Action: Execute PowerShell with script
```

**Example:**
```
Enter script path for persistence: C:\Scripts\monitor.ps1
[ℹ] Setting up persistence mechanism...
[✓] Persistence mechanism configured successfully
[ℹ] Task Name: SystemUpdate
[ℹ] Script Path: C:\Scripts\monitor.ps1
```

**Security Note:** This creates a legitimate scheduled task visible in Task Scheduler.

**Removal:** Use option [13] (Complete Cleanup) or manually via Task Scheduler.

---

#### 6️⃣ Show Current Configuration

**Purpose:** Display all current settings and state.

**Output Includes:**
- Network configuration (IP/Port)
- Hidden processes list
- Hidden ports list
- Hidden folders list
- System status (persistence, monitor job, test mode)

**Example:**
```
╔══════════════════════════════════════════════════════════════╗
║              CURRENT CONFIGURATION STATUS                    ║
╚══════════════════════════════════════════════════════════════╝

  [Network Configuration]
    Target IP:    192.168.1.100
    Target Port:  4444

  [Process Hiding]
    - notepad
    - calc

  [Port Hiding]
    - Port 80
    - Port 443

  [Folder Hiding]
    - C:\TestFolder

  [System Status]
    Persistence:  Enabled
    Monitor Job:  Running (ID: 12)
    Test Mode:    Active
```

---

#### 7️⃣ Filtered Task List

**Purpose:** Display running processes with configured filters applied.

**Features:**
- Filters out processes from option [2]
- Sorted by memory usage
- Top 30 processes shown
- Formatted table output

**Example:**
```
╔══════════════════════════════════════════════════════════════╗
║              FILTERED PROCESS LIST                           ║
╚══════════════════════════════════════════════════════════════╝

  Process Name                        PID        Memory (MB)
  ===================================  ==========  ===============
  firefox                             5432        1024.50 MB
  Teams                               6789        856.23 MB
  Code                                4321        645.12 MB
  ...
```

---

#### 8️⃣ Network Statistics

**Purpose:** Display network connections with port filters applied.

**Features:**
- Shows TCP and UDP connections
- Filters out ports from option [3]
- Protocol detection
- State information (ESTABLISHED, LISTEN, etc.)
- Limited to 50 connections

**Example:**
```
╔══════════════════════════════════════════════════════════════╗
║              NETWORK STATISTICS (FILTERED)                   ║
╚══════════════════════════════════════════════════════════════╝

  Proto        Local Address          Remote Address         State
  ============  ======================  ======================  ==========
  TCP           192.168.1.10:49672     40.112.72.205:443      ESTABLISHED
  TCP           0.0.0.0:445            *:*                    LISTEN
  UDP           0.0.0.0:5353           *:*                    N/A
  ...
```

---

#### 9️⃣ Background Monitor

**Purpose:** Start an asynchronous PowerShell job that monitors system activity.

**Monitoring Criteria:**
- Processes with CPU usage > 50%
- Processes with memory usage > 500MB
- Runs every 60 seconds

**Example:**
```
╔══════════════════════════════════════════════════════════════╗
║              BACKGROUND MONITOR (TEST MODE)                  ║
╚══════════════════════════════════════════════════════════════╝

[ℹ] Starting background monitor...
[✓] Background monitor started (Job ID: 12)
[ℹ] Monitor will run every 60 seconds
```

**Check Job Output:**
```powershell
Receive-Job -Id 12  # Replace 12 with your Job ID
```

**Stop Monitor:** Use option [12] (Rollback) or option [13] (Complete Cleanup).

---

#### 🔟 VM/Debugger Detection

**Purpose:** Detect if running in a virtual machine or with a debugger attached.

**Detection Methods:**
1. Manufacturer check (Win32_ComputerSystem)
2. BIOS serial number (Win32_BIOS)
3. Video controller (Win32_VideoController)
4. VM-specific processes (vmtoolsd, vboxservice)
5. Debugger detection (kernel32.dll::IsDebuggerPresent)

**Example Output (VM Detected):**
```
╔══════════════════════════════════════════════════════════════╗
║              VM/DEBUGGER DETECTION                           ║
╚══════════════════════════════════════════════════════════════╝

[ℹ] Running VM detection checks...
[⚠] VM Indicator: VMware, Inc.
[⚠] VM Indicator: BIOS - VMware-56 4d ...
[⚠] VM Indicator: Video - VMware SVGA 3D

  [Detection Results]
[✗] VIRTUAL MACHINE DETECTED

  Indicators found:
    • Manufacturer: VMware, Inc.
    • BIOS Serial: VMware-56 4d ...
    • Video: VMware SVGA 3D

  [Debugger Detection]
[✓] No debugger detected
```

**Example Output (Physical Hardware):**
```
[✓] No VM indicators detected
  System appears to be running on physical hardware

  [Debugger Detection]
[✓] No debugger detected
```

---

#### 1️⃣1️⃣ State History

**Purpose:** View chronological list of all actions taken during the session.

**Information Displayed:**
- Action number
- Timestamp
- Action description
- Changes made

**Example:**
```
╔══════════════════════════════════════════════════════════════╗
║              STATE HISTORY                                   ║
╚══════════════════════════════════════════════════════════════╝

  Total Actions: 5

  [1] 2025-12-28 14:30:57
      Action: Network Configuration
      Changes:
        - IP : 192.168.1.100
        - Port : 4444

  [2] 2025-12-28 14:32:15
      Action: Process Hiding Configuration
      Changes:
        - Processes : notepad calc chrome

  [3] 2025-12-28 14:35:42
      Action: Persistence Setup
      Changes:
        - TaskName : SystemUpdate
        - ScriptPath : C:\Scripts\monitor.ps1
  ...
```

---

#### 1️⃣2️⃣ Rollback Last Action

**Purpose:** Undo the most recent operation using state snapshots.

**Supported Rollbacks:**
- Persistence setup → Removes scheduled task
- Background monitor → Stops and removes job
- Process configuration → Restores previous list
- Port configuration → Restores previous list
- Folder hiding → Restores folder visibility

**Example:**
```
[⚠] Rolling back: Persistence Setup
[ℹ] Removing persistence mechanism...
[✓] Scheduled task removed
[✓] Rollback completed successfully
```

**Limitations:**
- Only one-level undo (not multi-level)
- Some actions may not be fully reversible
- Network configuration rollback only affects state (no network changes)

---

#### 1️⃣3️⃣ Complete Cleanup & Reset

**Purpose:** Reset all configurations, remove all artifacts, restore system to pre-execution state.

**Cleanup Actions:**
1. Remove scheduled task ("SystemUpdate")
2. Stop and remove background jobs
3. Restore visibility to all hidden folders
4. Clear hidden processes list
5. Clear hidden ports list
6. Clear network configuration
7. Clear state history

**Safety:** Requires user confirmation (y/N).

**Example:**
```
╔══════════════════════════════════════════════════════════════╗
║              COMPLETE CLEANUP & RESET                        ║
╚══════════════════════════════════════════════════════════════╝

  Are you sure you want to perform complete cleanup? (y/N): y
[⚠] Starting complete cleanup...
[ℹ] Removing persistence mechanism...
[✓] Scheduled task removed
[ℹ] Stopping background monitor...
[✓] Background monitor stopped
[✓] Folder visibility restored: C:\TestFolder
[✓] Complete cleanup finished successfully
[✓] All configurations reset to defaults
```

---

## 🏗️ Architecture

### High-Level Overview

```
┌─────────────────────────────────────────────────────────────┐
│                 UserLand Rootkit CLI v2.0                   │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌──────────────────────────────────────────────────────┐  │
│  │  UI Layer (ASCII Art, Menus, Color Output)          │  │
│  └────────────────────┬─────────────────────────────────┘  │
│                       │                                     │
│  ┌────────────────────┴─────────────────────────────────┐  │
│  │  Configuration Layer (IP, Ports, Paths)             │  │
│  └────────────────────┬─────────────────────────────────┘  │
│                       │                                     │
│  ┌────────────────────┴─────────────────────────────────┐  │
│  │  State Management (Snapshots, History, Rollback)    │  │
│  └────────────────────┬─────────────────────────────────┘  │
│                       │                                     │
│  ┌────────────────────┴─────────────────────────────────┐  │
│  │  Core Functions (Hiding, Persistence, Detection)    │  │
│  └────────────────────┬─────────────────────────────────┘  │
│                       │                                     │
│  ┌────────────────────┴─────────────────────────────────┐  │
│  │  Windows API Layer (Cmdlets, WMI, P/Invoke)         │  │
│  └──────────────────────────────────────────────────────┘  │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

For detailed architecture documentation, see [ARCHITECTURE.md](ARCHITECTURE.md).

### Key Components

- **State Management System**: Tracks all configurations and changes
- **Snapshot System**: Creates restore points before each action
- **Error Handling**: Three-tier architecture for resilience
- **Configuration System**: Validates and stores user inputs
- **Core Functions**: Implements rootkit simulation techniques

---

## 🔒 Security & Legal

### ⚠️ CRITICAL: Legal Usage Requirements

**YOU MUST HAVE:**
- ✅ Written authorization for penetration testing
- ✅ Explicit consent from system owners
- ✅ Documented scope of engagement
- ✅ Isolated test environment (or production with approval)

**YOU MUST NOT:**
- ❌ Use on systems without permission
- ❌ Use for malicious purposes
- ❌ Deploy in production without authorization
- ❌ Violate any local, state, or federal laws

### Legal Disclaimer

```
This tool is provided for EDUCATIONAL and AUTHORIZED SECURITY TESTING purposes only.

Unauthorized access to computer systems is illegal under:
- Computer Fraud and Abuse Act (CFAA) in the United States
- Computer Misuse Act in the United Kingdom
- Similar legislation in other jurisdictions

The developers (JD Digital Systems) assume NO LIABILITY for misuse of this tool.
Users are solely responsible for ensuring their use complies with all applicable laws.

By using this tool, you agree to use it only for:
1. Authorized penetration testing engagements
2. Personal systems you own
3. Educational purposes in controlled environments
4. Security research with proper ethics approval
```

### Ethical Use Guidelines

1. **Obtain Authorization**: Always get written permission
2. **Define Scope**: Clearly document what you're testing
3. **Minimize Impact**: Use in test environments when possible
4. **Document Everything**: Keep logs of all activities
5. **Responsible Disclosure**: Report findings ethically
6. **Clean Up**: Always run option [13] after testing

### Test Mode Enforcement

This framework **ALWAYS** runs in test mode:
- ✅ Fully visible console window
- ✅ All operations logged
- ✅ No stealth mechanisms
- ✅ Educational transparency

This is intentional to prevent malicious use and reinforce ethical testing principles.

---

## 🐛 Troubleshooting

### Common Issues

#### Issue: "Not running as Administrator"

**Symptom:** Warning message at startup

```
[⚠] WARNING: Not running as Administrator. Some features may not work.
```

**Solution:**
```powershell
# Right-click PowerShell icon → "Run as Administrator"
# Then navigate to script and execute
cd C:\PenTest\UserLand
.\UserLand-Rootkit.ps1
```

**Affected Features:**
- Folder hiding (requires admin)
- Persistence setup (requires admin)
- Scheduled task operations (requires admin)

---

#### Issue: "Execution Policy Error"

**Symptom:**
```
.\UserLand-Rootkit.ps1 : File cannot be loaded because running scripts is disabled...
```

**Solution:**
```powershell
# Temporary (current session only)
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass

# Then run script
.\UserLand-Rootkit.ps1

# OR run directly with bypass
powershell.exe -ExecutionPolicy Bypass -File .\UserLand-Rootkit.ps1
```

**Note:** Script includes `Set-ExecutionPolicy Bypass -Scope Process -Force` at the top, but may require initial bypass to execute.

---

#### Issue: "Scheduled Task Already Exists"

**Symptom:**
```
[⚠] Persistence already configured
```

**Solution 1 (via UI):**
```
1. Select option [13] (Complete Cleanup)
2. Confirm with 'y'
3. Retry option [5]
```

**Solution 2 (manual):**
```powershell
# Check for task
Get-ScheduledTask -TaskName "SystemUpdate"

# Remove manually
Unregister-ScheduledTask -TaskName "SystemUpdate" -Confirm:$false

# Retry in UI
```

---

#### Issue: "Background Job Won't Stop"

**Symptom:** Monitor job persists after cleanup

**Solution:**
```powershell
# List all jobs
Get-Job

# Identify UserLand job (look for ScriptBlock with monitoring logic)
# Stop specific job
Stop-Job -Id <JobID>
Remove-Job -Id <JobID>

# Nuclear option: Remove ALL jobs
Get-Job | Stop-Job
Get-Job | Remove-Job
```

---

#### Issue: "Folder Still Hidden After Cleanup"

**Symptom:** Folder remains hidden in File Explorer

**Solution 1 (manual attribute change):**
```powershell
# Restore normal attributes
$folder = Get-Item "C:\TestFolder" -Force
$folder.Attributes = "Normal"
```

**Solution 2 (File Explorer):**
```
1. Open File Explorer
2. Click "View" tab
3. Check "Hidden items"
4. Right-click folder → Properties
5. Uncheck "Hidden" → Apply
```

---

#### Issue: "Invalid IP Address / Port"

**Symptom:**
```
[✗] Invalid IP format
[✗] Invalid port number
```

**Solutions:**

**IP Address:**
- Must be format: `xxx.xxx.xxx.xxx`
- Each octet 0-255
- Examples: `192.168.1.1`, `10.0.0.50`, `172.16.5.100`
- NOT: `localhost`, `example.com`, `2001:db8::1`

**Port:**
- Must be integer 1-65535
- Examples: `80`, `443`, `4444`, `8080`
- NOT: `http`, `0`, `99999`

---

#### Issue: "Debugger Detection False Positive"

**Symptom:** Debugger detected when none is attached

**Causes:**
- Some antivirus software
- Debugging features in IDEs
- System monitoring tools

**Solution:**
- Temporarily disable AV (if authorized)
- Close monitoring tools (Process Hacker, x64dbg, etc.)
- Run in clean VM

---

#### Issue: "VM Detection False Negative"

**Symptom:** VM not detected when running in virtual machine

**Causes:**
- Advanced VM hiding (VMware anti-detection)
- Misconfigured VM settings
- Bare metal hypervisors

**Solution:**
- Check VM settings (expose hardware signatures)
- Verify WMI queries return VM data:
  ```powershell
  Get-WmiObject Win32_ComputerSystem | Select Manufacturer
  Get-WmiObject Win32_BIOS | Select SerialNumber
  ```

---

### Performance Issues

#### Slow Menu Navigation

**Cause:** Large state history

**Solution:**
```
Use option [13] to reset state history periodically
```

#### Network Statistics Slow

**Cause:** Large number of connections

**Solution:**
- Script limits to 50 connections (already optimized)
- Close unnecessary network applications

---

### Getting Help

If you encounter issues not covered here:

1. **Check Documentation**:
   - [ARCHITECTURE.md](ARCHITECTURE.md) - Technical details
   - [CHANGELOG.md](CHANGELOG.md) - Known issues

2. **Check PowerShell Version**:
   ```powershell
   $PSVersionTable.PSVersion
   # Should be 5.1 or higher
   ```

3. **Enable Verbose Logging**:
   - Already enabled in test mode
   - Check timestamps in status messages

4. **Collect Debug Info**:
   ```powershell
   # System info
   Get-ComputerInfo | Select WindowsVersion, OsArchitecture

   # PowerShell version
   $PSVersionTable

   # Execution policy
   Get-ExecutionPolicy -List
   ```

---

## ❓ FAQ

### General Questions

**Q: Is this a real rootkit?**
A: No, it's a simulation framework for educational purposes. It demonstrates rootkit techniques but operates transparently (test mode) and doesn't employ kernel-level mechanisms.

**Q: Will antivirus detect this?**
A: Possibly. Some AV may flag it due to:
- Scheduled task creation
- Process enumeration
- Debugger detection
- Folder attribute modification

This is expected behavior. Use in isolated test environments.

**Q: Can I use this in production?**
A: Only with explicit authorization. This tool can:
- Create persistence mechanisms
- Modify system attributes
- Generate alerts in security monitoring systems

Always test in isolated environments first.

**Q: Does this work on Linux/Mac?**
A: No, it's Windows-specific. Uses PowerShell cmdlets and Windows APIs.

---

### Technical Questions

**Q: What's the difference between v1.x and v2.0?**
A: See [CHANGELOG.md](CHANGELOG.md#200---2025-12-28) for comprehensive comparison. Key improvements:
- Interactive CLI (+14 menu options)
- State management system (+rollback)
- Error handling (+380% more handlers)
- User input configuration (+6 inputs)
- Documentation (+2300% more lines)

**Q: How does the rollback system work?**
A: Before each action, the script creates a state snapshot containing:
- Timestamp
- Action description
- Complete previous state
- Changes made

Rollback restores the previous state and reverses changes (removes tasks, stops jobs, restores visibility).

**Q: Why only one-level undo?**
A: Simplicity and safety. Multi-level undo increases complexity and risk of state corruption. Future versions may support deeper undo.

**Q: Are state snapshots saved to disk?**
A: No, state exists only in memory. When the script exits, state is lost. This is by design for security.

**Q: Can I extend the framework with my own functions?**
A: Yes! See [ARCHITECTURE.md](ARCHITECTURE.md#extensibility) for guidance on:
- Adding menu items
- Creating new functions
- Implementing rollback handlers

---

### Security Questions

**Q: Is this tool detectable?**
A: Yes, intentionally. Test mode ensures:
- Visible console window
- Logged operations
- Scheduled tasks visible in Task Scheduler
- Jobs visible in `Get-Job`

Advanced defenders will detect:
- Process enumeration patterns
- WMI queries
- Scheduled task creation
- Folder attribute changes

**Q: Can this evade EDR/AV?**
A: Not designed to. This is an educational tool. EDR/AV may detect:
- PowerShell execution
- Scheduled task creation
- Debugger detection API calls
- System enumeration

**Q: Does this leave forensic artifacts?**
A: Yes:
- Scheduled tasks (HKLM registry, XML files)
- PowerShell event logs (Event ID 4104, 4103)
- File attribute changes (MFT records)
- Process creation logs

Always use option [13] to clean up.

**Q: Can blue team detect this?**
A: Absolutely. Detection opportunities:
- PowerShell logging (script block logging)
- Scheduled task monitoring
- WMI query monitoring
- Behavioral analytics
- Process enumeration patterns

---

### Operational Questions

**Q: How long does a session last?**
A: Until you exit (option [0]). State persists in memory throughout.

**Q: Can I run multiple instances?**
A: Technically yes, but not recommended:
- Scheduled task conflicts (both try to create "SystemUpdate")
- State confusion
- Resource contention

**Q: What happens if I close the window without cleanup?**
A: Artifacts persist:
- Scheduled tasks remain
- Background jobs may remain (check `Get-Job`)
- Folders stay hidden

Always use option [13] before exiting.

**Q: Can I automate this script?**
A: Not easily by design. Interactive menu prevents unattended use. You could modify the code, but this defeats the educational purpose.

---

## 🤝 Contributing

### We Welcome Contributions!

**Areas for Contribution:**
- Bug fixes
- New detection methods
- Additional rootkit techniques
- Documentation improvements
- Performance optimizations
- Multi-level rollback system
- Export/import configuration

### Contribution Guidelines

1. **Fork the Repository**
2. **Create Feature Branch**: `git checkout -b feature/YourFeature`
3. **Follow Code Style**:
   - Verbose parameter names
   - Comprehensive error handling
   - Comment complex logic
   - Add to state management system
4. **Test Thoroughly**: In isolated VM
5. **Document**: Update README/ARCHITECTURE/CHANGELOG
6. **Submit Pull Request**: With detailed description

### Code of Conduct

- Respect ethical hacking principles
- Only submit code for authorized testing
- Maintain educational focus
- No malicious contributions
- Credit original authors

---

## 👏 Credits

### Development

**Developed by:** [JD Digital Systems](https://jddigitalsystems.com)

**Framework Author:** JD Digital Systems
**Architecture Design:** JD Digital Systems
**Documentation:** JD Digital Systems
**Testing & QA:** JD Digital Systems

### Version History

- **v2.0.0** (2025-12-28): Complete framework overhaul by JD Digital Systems
- **v1.0.0** (2024): Original proof-of-concept

### Acknowledgments

- **PowerShell Community**: Excellent documentation and examples
- **Windows Internals Authors**: Mark Russinovich, David Solomon, Alex Ionescu
- **Security Research Community**: Ongoing research into rootkit techniques
- **Penetration Testing Community**: Real-world feedback and use cases

### References

- Windows Scheduled Tasks API Documentation
- PowerShell Background Jobs Documentation
- Windows Management Instrumentation (WMI) Reference
- *Windows Internals* (Russinovich, Solomon, Ionescu)
- *The Rootkit Arsenal* (Bill Blunden)
- *Practical Malware Analysis* (Sikorski, Honig)

---

## 📄 License

### Educational Use License

```
Copyright (c) 2025 JD Digital Systems

Permission is hereby granted to use, copy, modify, and distribute this software
for EDUCATIONAL and AUTHORIZED SECURITY TESTING purposes only, subject to the
following conditions:

1. The software must only be used for:
   - Authorized penetration testing engagements
   - Security research in controlled environments
   - Educational purposes (cybersecurity training)
   - Personal testing on owned systems

2. The software must NOT be used for:
   - Unauthorized access to computer systems
   - Malicious activities of any kind
   - Circumventing security controls without permission

3. The above copyright notice and this permission notice shall be included in
   all copies or substantial portions of the software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR ANY CLAIM, DAMAGES OR
OTHER LIABILITY ARISING FROM THE USE OF THE SOFTWARE.

Users assume all responsibility for ensuring their use complies with applicable laws.
```

---

## 📞 Contact

**Issues & Bugs:** [GitHub Issues](https://github.com/jddigitalsystems/userland-rootkit/issues)
**Security Concerns:** security@jddigitalsystems.com
**General Inquiries:** info@jddigitalsystems.com

---

<div align="center">

**⚠️ Use Responsibly | Test Ethically | Secure the Future ⚠️**

---

**UserLand Rootkit Testing Framework v2.0.0**
*Developed by JD Digital Systems*

*For Authorized Security Testing Only*

</div>

---

**End of README**
