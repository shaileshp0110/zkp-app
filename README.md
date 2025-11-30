# Tauri + React + Typescript

This template should help get you started developing with Tauri, React and Typescript in Vite.

## Generated Documentation Artifacts

During the development workflow, Antigravity creates several documentation artifacts that are stored outside the project source tree, under the hidden `.gemini` directory. You can view them directly with an editor or the command line.

| Artifact | Absolute Path |
|----------|---------------|
| Implementation Plan | `/Users/shaileshpatil/.gemini/antigravity/brain/07b18f43-ca0b-4c4c-8dc5-d3cdafa82399/implementation_plan.md` |
| Walkthrough | `/Users/shaileshpatil/.gemini/antigravity/brain/07b18f43-ca0b-4c4c-8dc5-d3cdafa82399/walkthrough.md` |
| Architecture Diagram | `/Users/shaileshpatil/.gemini/antigravity/brain/07b18f43-ca0b-4c4c-8dc5-d3cdafa82399/architecture.md` |
| Task Tracker | `/Users/shaileshpatil/.gemini/antigravity/brain/07b18f43-ca0b-4c4c-8dc5-d3cdafa82399/task.md` |

You can open any of these files with VS Code, e.g.:
```bash
code /Users/shaileshpatil/.gemini/antigravity/brain/07b18f43-ca0b-4c4c-8dc5-d3cdafa82399/implementation_plan.md
```

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

## Development Workflow

### Protobuf & Data Exchange
This project uses Protocol Buffers (Protobuf) for type-safe and efficient data exchange between the Rust backend and TypeScript frontend.

**1. Compile Protobuf for Frontend**
If you modify `src-tauri/proto/zkp.proto`, you must regenerate the TypeScript types:
```bash
npm run proto:gen
```
This updates `src/zkp.ts`.

**2. Build the Application**
To build the Rust backend (which automatically compiles the `.proto` files) and the frontend:
```bash
npm run tauri build
```

**3. Run in Development Mode**
To run locally with hot-reloading:
```bash
npm run tauri dev
# or for iOS
npm run tauri ios dev
```

**Troubleshooting iOS Simulator Issues:**

If `npm run tauri ios dev` fails with "Unable to lookup in current state: Shutdown", the simulator needs to be booted first:

```bash
# Option 1: List all available simulators and their UDIDs
xcrun simctl list devices

# Option 2: Boot a specific simulator (replace UDID with one from the list above)
xcrun simctl boot <SIMULATOR_UDID>

# Option 3: Just open the Simulator app and let it boot
open -a Simulator

# Then run the dev command again
npm run tauri ios dev
```