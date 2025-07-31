import { createMachine, setup } from "xstate";

export default setup({
  types: {} as {
    tray: Tray;
  },
  actions: {},
}).createMachine({
  id: "createTray",
  initial: "naming",
  states: {
    naming: {},
  },
});
