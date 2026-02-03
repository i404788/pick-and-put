# Pick-and-put

A custom backend/frontend for the Neoden K1830.

> NOTE: we've heard from distributors that the communication somewhere after revision E of the machine; this software is currently for early revision that use only Ethernet. We are working on rebuilding it with a modular system which supports the new RS485 connection; so consider the current version alpha.


## Setup

There are 2 artifacts needed to run:

- pick-and-put-app (Frontend)
- pick-and-put-proxy (Backend)

We currently run the frontend in docker and the backend as a binary executable.

Most of the calibration happens inside the app under `Testing` tab; only the Head cameras are currently not available to be done automatically.

Under `Feeders` and `Nozzles` you can add/adjust the feeder & nozzle settings of your machine. You can configure which nozzles are active under `Active > Active Nozzles`

Programs are added through `kicad_pcb` files directly, it detects fiducials as defined in `pick-and-put-lib/src/kicad/kicad_file.rs`.
This automatically adds the kicad footprints to the component library.

While adding feeders to the machine, you can track/move them under `Active > Active Feeders`.

Then for not yet configured footprints, they can be configured inside of `Components > {Component} > Configure` which will guide you through the process.

After this a program can be started with `Active > Active Run` which automatically optimize the pickup-path/feeder-allocations, and configure the conveyor on initialization.

## Screenshots

![ActiveRun Page](./docs/ActiveRun.png)

![Components Page](./docs/Components.png)

![Component Page](./docs/Component.png)

![Tray Feeder Page](./docs/Tray.png)

![Active Feeder Page](./docs/ActiveFeeders.png)
