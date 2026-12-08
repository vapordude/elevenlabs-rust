# Rust Port Specification: ElevenLabs SDK

## Overview
This document outlines the specification, sprints, gates, deliverables, and stages for porting the ElevenLabs Python SDK to Rust. The project adheres to **Compound Engineering** and **Zero Debt Code Practice**, meaning each stage builds upon the solid foundation of the previous one without introducing technical debt, shortcuts, or external dependencies (no `reqwest`, `serde`, `tokio`, or other crates).

Everything, from the async runtime to JSON parsing, HTTP client, TLS implementation, and WebSocket handling, will be written from scratch using only the Rust standard library.

## Core Constraints & Principles
1. **Zero External Dependencies**: Absolutely no usage of `Cargo.toml` dependencies outside of `std`.
2. **Compound Engineering**: Incremental, composable architecture where each module is mathematically sound, rigorously tested, and easily composable.
3. **Zero Debt Code Practice**: 100% test coverage, comprehensive inline documentation (`rustdoc`), strict adherence to Rust's memory safety rules without `unsafe` blocks unless formally proven necessary, and immediate resolution of any linting (`clippy`) warnings.
4. **Feature Parity**: The resulting Rust SDK must have the same capabilities as the Python SDK, including synchronous and asynchronous clients, realtime TTS streaming, Speech Engine web sockets, and all REST endpoints.

---

## Stage 1: Foundation (The Primitives)
In this stage, we construct the fundamental building blocks required for networking and serialization.

### Sprint 1: Data Serialization & Deserialization
*   **Goal**: Create a custom, reflection-free JSON parser and emitter.
*   **Deliverables**:
    *   `json::Value` enum representing JSON data types.
    *   Zero-copy JSON parser from `&str`/`&[u8]` to `json::Value`.
    *   Macro system (or code-generation spec) to map Rust `struct`s to `json::Value` without `serde`.
*   **Gate 1**:
    *   JSON parser must successfully parse the entire `types/` directory JSON schema equivalents.
    *   Zero memory leaks, panics, or unhandled UTF-8 edge cases.

### Sprint 2: The Async Runtime
*   **Goal**: Implement a minimal, efficient asynchronous event loop using standard OS polling (e.g., `epoll` for Linux, `kqueue` for macOS, `IOCP` for Windows).
*   **Deliverables**:
    *   `Runtime` struct capable of polling futures.
    *   Reactor and Executor implementation.
    *   Timer mechanisms and Waker implementations.
*   **Gate 2**:
    *   Can run a concurrent sleep and I/O wait task successfully.
    *   CPU usage at idle must be 0%.

### Sprint 3: Transport Layer Security (TLS) & TCP
*   **Goal**: Build a bare-bones TLS 1.2/1.3 client implementation over standard `TcpStream` for secure API communication.
*   **Deliverables**:
    *   Handshake protocol implementation.
    *   Symmetric and asymmetric cryptographic primitives (AES-GCM, SHA256, RSA/ECC) implemented purely in Rust using standard library math.
    *   X.509 certificate validation.
*   **Gate 3**:
    *   Successfully establish a secure connection to `api.elevenlabs.io` and perform a basic `GET` request manually.

---

## Stage 2: Networking Protocol (The Transport)
Building upon the foundation to implement HTTP and WebSockets.

### Sprint 4: HTTP/1.1 Client
*   **Goal**: Create a fully functional asynchronous HTTP/1.1 client.
*   **Deliverables**:
    *   Request/Response builder pattern.
    *   Header parsing and connection pooling.
    *   Chunked transfer encoding support (crucial for streaming TTS).
    *   Multipart form data generation for voice cloning endpoints.
*   **Gate 4**:
    *   Successful mock calls to all primary HTTP methods (GET, POST, DELETE, PATCH).
    *   Streaming response capability proven with a mock local server.

### Sprint 5: WebSocket Client & Server
*   **Goal**: Implement RFC 6455 (WebSockets) for real-time conversational AI and Speech Engine.
*   **Deliverables**:
    *   WebSocket framing, masking, and ping/pong keep-alives.
    *   Integration with the custom TLS and async runtime.
    *   Client capabilities (for Realtime TTS) and Server capabilities (for Speech Engine webhooks).
*   **Gate 5**:
    *   Can maintain a duplex streaming connection.

---

## Stage 3: The ElevenLabs SDK (The Application)
Mapping the generated Python SDK structure to idiomatic Rust.

### Sprint 6: Code Generation Pipeline & Type Definitions
*   **Goal**: Since the Python code is heavily auto-generated (e.g., by Fern), we must create a code generator (or manually write) the 100+ types and models.
*   **Deliverables**:
    *   All structs in the `types/` directory defined in Rust.
    *   Custom serialization/deserialization traits implemented for all types.
*   **Gate 6**:
    *   Compilation succeeds.
    *   All structures can round-trip through the JSON parser.

### Sprint 7: REST API Client Implementation
*   **Goal**: Implement all REST endpoints organized by domain.
*   **Deliverables**:
    *   `client::ElevenLabs` and `client::AsyncElevenLabs` structs.
    *   Modules implemented: `voices`, `text_to_speech`, `models`, `history`, `dubbing`, `audio_isolation`, `projects`, etc.
*   **Gate 7**:
    *   Integration tests successfully hit live ElevenLabs endpoints using a test API key.

---

## Stage 4: Advanced Real-time Features
Porting the complex, stateful streaming features.

### Sprint 8: Real-time TTS & Conversational AI
*   **Goal**: Port `realtime_tts.py` and the `conversational_ai` module.
*   **Deliverables**:
    *   Input streaming mechanisms handling text chunks.
    *   Audio byte chunk stream yielding back to the user.
    *   Microphone input and speaker output wrappers (if possible via OS standard bindings, otherwise defining strict FFI interfaces that compile with the standard library).
*   **Gate 8**:
    *   A running conversational agent using custom WebSockets.

### Sprint 9: Speech Engine
*   **Goal**: Port the `speech_engine` server capabilities.
*   **Deliverables**:
    *   WebSocket server accepting ElevenLabs API connections.
    *   Transcript parsing and LLM integration hooks.
*   **Gate 9**:
    *   Successful bidirectional speech engine interaction.

---

## Stage 5: Finalization (Zero Debt Verification)

### Sprint 10: Security, Auditing, and Documentation
*   **Goal**: Finalize the codebase to strict Zero Debt standards.
*   **Deliverables**:
    *   Comprehensive audit of the custom TLS and crypto logic.
    *   Memory profiling (Valgrind/Miri) to ensure no memory leaks or undefined behaviors.
    *   Fuzz testing the custom JSON and HTTP parsers.
    *   Complete `rustdoc` for all public and internal APIs.
*   **Gate 10 (Final Gate)**:
    *   100% pass rate on all fuzzing, profiling, unit, and integration tests. No unhandled errors (no `.unwrap()` or `.expect()` without formal proofs).
