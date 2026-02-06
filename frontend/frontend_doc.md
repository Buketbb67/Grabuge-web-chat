# Grabuge Frontend

This repository contains the frontend application for **Grabuge**, built with **Next.js (App Router)** and designed around a scalable, modular architecture.  
This document describes the project structure, architectural decisions, and the standard workflow for implementing new features.

---

## 🏛️ Architecture Overview

The frontend follows a **layer-based, modular architecture** to clearly separate responsibilities and ensure long-term maintainability.

### Project Structure

src/
├── app/ # Routing & orchestration (Next.js App Router)
├── components/ # UI & feature components
│ ├── ui/ # Reusable, generic components
│ └── chat/ # Feature-specific components
├── services/ # API & data access layer
├── hooks/ # State management & real-time logic
├── lib/ # Core instances & shared configuration
└── types/ # Global TypeScript type definitions


### Layer Responsibilities

| Layer | Description |
|------|-------------|
| `src/app` | **Routing & Orchestration**  
Contains App Router pages. Each `page.tsx` acts as a controller, initializing data, managing state, and coordinating services, hooks, and components. |
| `src/components` | **View Layer**  
Split into reusable UI atoms (`ui`) and feature-specific components (`chat`). Components remain presentational and receive data via props. |
| `src/services` | **Data Access Layer**  
Centralized Axios-based services responsible for communicating with the Rust backend. |
| `src/hooks` | **State & Real-time Logic**  
Encapsulates side effects, WebSocket lifecycles, and permission logic. |
| `src/lib` | **Core Configuration**  
Shared instances such as the Axios client with authentication interceptors and debug logging. |
| `src/types` | **Type Definitions**  
Single source of truth for all TypeScript interfaces used across the application. |

---

## 🚀 Feature Development Workflow

Follow this standardized pipeline when adding new features (e.g. **Pinned Messages**).

---

### 1️⃣ Define the Data Contract

Update or create interfaces in `src/types/`.

- Define all new properties up front
- Ensures strong type safety across services, hooks, and components
- Enables IDE autocompletion and compile-time validation

---

### 2️⃣ Implement the Service Layer

Add the required REST methods inside the appropriate file in `src/services/`.

**Guidelines:**
- Always return typed Promises:
  ```ts
  Promise<Message>

- Use the shared Axios instance from:
src/lib/api.ts

This guarantees:

- Authorization headers (Bearer tokens)

- Centralized error handling

- Debug logging consistency

3️⃣ Configure Real-time Events (Optional)

For features that require live updates across clients, extend the WebSocket logic.

Location:
src/hooks/useChatSocket.ts

Steps:

- Register new socket listeners (e.g. message_pinned)

- Update local state immediately in the callback

- Keep socket handlers isolated and focused

4️⃣ Build UI Components

Create or update components in:

- src/components/chat/ for feature-specific UI

- src/components/ui/ for reusable atoms

Component Rules:

- Components must remain presentational

- No direct API or socket logic

- Receive all data and callbacks via props

Example:
<ChatWindow
  messages={messages}
  onDeleteMessage={handleDeleteMessage}
/>

5️⃣ Orchestrate in the Page Layer

Wire everything together inside the corresponding page.

src/app/chat/page.tsx

Responsibilities:

- Fetch initial data via Services

- Manage state and side effects via Hooks

- Subscribe to WebSocket events

- Pass state and handlers down to components

This layer acts as the single orchestration point for the feature.

🛠️ Core Development Principles
✅ Type Safety

Never use any

Always cast backend responses to their corresponding interfaces

🔐 Permissions First

Use useServerRole to gate UI and actions

Roles include:

owner

admin

member

🐛 Debug Visibility

Enable DEBUG_MODE in:
src/lib/api.ts
- Logs outgoing requests and incoming responses to the console

📌 Summary

This frontend architecture enforces:

- Clear separation of concerns

- Strong type safety

- Predictable data flow

- Scalable real-time features
