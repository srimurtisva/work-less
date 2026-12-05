# Goal
Move network interaction from crux core to a new network shell using **EffectRouter**
## Contract
### From the **core**
Start
Connect
Send Message
Disconnect
Get status
### From shell to core
Started
Message recieved
Connnected
Disconnected

## Old - new flows
In the **old** schema  p2p is subapp of its parent app in the core.
In the **new** schema network interaction is separated in a shell.

## Border of responsibility
The network shell takes commands from the core, processes them, gives result. Core keeps correspoonding information about the network state.

## Steps to do
1. Explore the existing sate of the project.
2. First version of EffectRouter is ready in 'ffi.rs' and in 'native_gui_shell.rs'
**3. First step in connecting core and shell is done. Now the dummy gui shell from native_gui_shell.rs is starting the networking shell by sending "Start" event to the core in a test and after a couple of seconds receives rendering effect as a result of the networking been started successfuly.
**
- Deal with the 'RouterResolver' duplication.
- Start using sintaxic sugar '?' and convert errors to messages separatly to the optimistic line of code.

 - Focus on SyncShell p2p module and make it working just like the old p2p subapp.
- Adjast the desktop version to work with the network shell.
 - Devide networking crate into a separate modulies according to the iroh packages
- Rename crate 'p2p' to 'network'. Remove 'iroh' from file names.

As a last step think of organizing project 'capabilities' in correspondance to the crux pattern.
