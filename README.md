# NovaCred

> Privacy-preserving anonymous credentials for the Stellar ecosystem.

NovaCred is an open-source implementation of the **OpenAC Anonymous Credential System** built using Rust, Zero-Knowledge Proofs, and Stellar Soroban.

The project enables organizations to issue verifiable credentials that users can prove possession of **without revealing their identity**, while supporting:

* Anonymous Credentials
* Selective Disclosure
* Unlinkable Presentations
* Zero-Knowledge Proofs
* Credential Revocation
* Multi-Issuer Support
* Stellar Integration
* Soroban Smart Contracts

The long-term vision is to provide an open identity layer for the Stellar ecosystem that allows users to privately authenticate and authorize themselves without exposing unnecessary personal information.

---

# Motivation

Traditional authentication requires users to repeatedly disclose their identities.

NovaCred follows the OpenAC design by allowing users to prove statements about their credentials instead of revealing the credentials themselves.

Examples include proving:

* I am over 18.
* I am a university student.
* I own a valid professional certification.
* I belong to a DAO.
* I possess a valid membership credential.

without revealing:

* name
* address
* student ID
* credential identifier
* wallet identity

Each presentation is unlinkable from previous presentations.

---

# Features

* Anonymous Credentials
* Selective Attribute Disclosure
* Zero-Knowledge Proof Generation
* Credential Revocation
* Multi-Issuer Architecture
* Wallet-based Credential Storage
* Soroban Integration
* Rust-first Implementation
* WebAssembly Wallet SDK
* Modern React Interface

---

# System Architecture

```
                        +----------------------+
                        |      Issuer API      |
                        +----------+-----------+
                                   |
                          Issues Credentials
                                   |
                                   v
                      +---------------------------+
                      |      Holder Wallet        |
                      | React + WASM Wallet SDK   |
                      +-------------+-------------+
                                    |
                          Generates ZK Proof
                                    |
                                    v
                      +---------------------------+
                      |      Verifier API         |
                      +-------------+-------------+
                                    |
                          Optional On-chain Action
                                    |
                                    v
                      +---------------------------+
                      |     Soroban Contracts      |
                      +---------------------------+
```

---

# Repository Layout

```
novacred/

apps/
    issuer-api/
    verifier-api/
    wallet/

contracts/
    credential-registry/
    revocation-registry/
    authorization/

circuits/
    credential/
    presentation/
    revocation/

crates/
    openac-core/
    crypto/
    credential/
    issuer/
    verifier/
    wallet-sdk/
    storage/
    common/

sdk/
    ts-sdk/

docs/
```

---

# Project Components

## Rust Crates

### openac-core

Core protocol implementation.

Contains:

* protocol definitions
* credential types
* proof interfaces
* serialization
* statement representation

---

### crypto

Low-level cryptographic primitives.

Contains:

* commitments
* transcript
* hashing
* signatures
* randomness
* Merkle utilities

---

### credential

Credential lifecycle.

Responsible for:

* issuance format
* credential parsing
* selective disclosure
* validation

---

### issuer

Implements issuer-side logic.

Responsible for:

* issuing credentials
* issuer keys
* issuer metadata
* policies

---

### verifier

Responsible for:

* verifying presentations
* checking disclosure policies
* proof validation

---

### wallet-sdk

Compiled to WebAssembly.

Provides:

* credential storage
* proof generation
* presentation builder

Runs entirely on the client.

---

### storage

Storage abstraction.

Supports:

* IndexedDB
* PostgreSQL

---

### common

Shared utilities.

Contains:

* configuration
* errors
* traits
* helpers

---

# Backend Services

## Issuer API

Responsibilities

* authenticate users
* issue credentials
* revoke credentials
* publish issuer metadata

Endpoints

```
POST /issue
POST /revoke
GET /issuer
GET /schema
GET /status
```

---

## Verifier API

Responsibilities

* receive presentations
* verify ZK proofs
* evaluate disclosure policies

Endpoints

```
POST /verify
POST /challenge
GET /health
```

---

# Frontend

Built with:

* React
* TypeScript
* Vite
* TailwindCSS

Pages

* Home
* Dashboard
* Wallet
* Credentials
* Receive Credential
* Present Credential
* Issuer Explorer
* Verification Demo
* Settings

Major Components

* Credential Card
* Disclosure Selector
* Proof Generator
* Presentation Preview
* Verification Status
* Wallet Connector
* Revocation Status
* Proof History

---

# Soroban Contracts

NovaCred contains three Soroban contracts.

## Credential Registry

Responsible for

* issuer registration
* schema registration
* issuer metadata

No credential attributes are stored on-chain.

---

## Revocation Registry

Responsible for

* revocation roots
* accumulator updates
* revocation verification

---

## Authorization

Responsible for

* proof-based authorization
* DAO membership
* application access control

---

# Zero-Knowledge Circuits

Three circuits are implemented.

## Credential Circuit

Proves possession of a valid credential.

---

## Presentation Circuit

Supports

* selective disclosure
* predicate proofs
* unlinkable presentations

---

## Revocation Circuit

Proves

* credential validity
* non-revocation
* accumulator membership

---

# Development Roadmap

## Phase 1

* Protocol implementation
* Cryptographic primitives
* Serialization

## Phase 2

* Credential issuance
* Credential verification
* Wallet SDK

## Phase 3

* Zero-Knowledge circuits
* Proof generation
* Proof verification

## Phase 4

* Soroban contracts

## Phase 5

* React wallet
* Developer SDK
* Documentation

## Phase 6

* Benchmarking
* Security review
* End-to-end testing

---

# Design Principles

NovaCred follows these principles:

* Privacy by default
* Unlinkability
* Minimal disclosure
* Modular architecture
* Blockchain-agnostic cryptographic core
* Thin blockchain integration
* Secure local credential storage
* Open standards where possible

---

# References

## Primary Reference

OpenAC: *Open Design for Transparent and Lightweight Anonymous Credentials* (IACR Cryptology ePrint Archive 2026/251).

## Additional Reading

* W3C Verifiable Credentials
* BBS Signatures
* Idemix
* Hyperledger AnonCreds
* zkSNARKs
* arkworks-rs
* Stellar Soroban Documentation

---

# License

Apache-2.0 OR MIT

---

# Status

🚧 Work in Progress

NovaCred is currently under active development and should not yet be used in production systems.

paper : https://eprint.iacr.org/2026/251.pdf?__cf_chl_f_tk=aOUqNSSmywgpz9I1kP0o26x4rqLUOu_hZ89aTH3rux0-1783124184-1.0.1.1-P6Xc_jcMbwDmciWBNa0ak6XlFgKeybWCI9SxfJRdHDM

Contributions, discussions, and security reviews are welcome.
