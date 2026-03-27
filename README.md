# 🔐 SecureCloud — Encrypted Patient Records API

A secure REST API for managing patient medical records with **AES-256-GCM encryption at rest**. All sensitive patient data (name, diagnosis, notes) is encrypted before being stored in the database, ensuring confidentiality even if the database is compromised.

There are definetly some security issues with this implementation. such as the downside of using a single master key, which is not ideal for a production environment.

This project was done in order to properly understand AES-256-GCM encryption and how it works.

## 🔒 Security Model

```
┌──────────────┐      plaintext      ┌──────────────┐     ciphertext + nonce     ┌──────────────┐
│   Client     │ ──────────────────► │   API Server │ ────────────────────────► │  PostgreSQL  │
│              │ ◄────────────────── │  (AES-256)   │ ◄──────────────────────── │              │
└──────────────┘      plaintext      └──────────────┘     ciphertext + nonce     └──────────────┘
```

- **Encryption algorithm**: AES-256-GCM (authenticated encryption)
- **Key management**: A single master key is loaded from env at startup
- **Per-field encryption**: Name, diagnosis, and notes are each encrypted with unique random 96-bit nonces
- **Data at rest**: Only ciphertext and nonces are stored in the database — no plaintext is ever persisted