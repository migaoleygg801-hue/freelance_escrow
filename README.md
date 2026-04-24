# Project Title

Freelance Escrow – A Freelancer Milestone Escrow Smart Contract on Stellar

## Project Vision

This project demonstrates a **freelancer milestone escrow system** built on Soroban and Stellar. It enables clients to lock funds for specific milestones, approve releases upon completion, raise disputes, and have them resolved by an admin. The goal is to provide a trustless, transparent mechanism for freelance payments on the Stellar blockchain.

---

## Description

A Soroban smart contract that manages a **milestone-based escrow system** for freelance work on Stellar Testnet. Clients can create milestones with locked funds, approve and release payment when milestones are completed, dispute if issues arise, and admins can resolve disputes fairly.

---

## Features

### 1. Milestone Creation
- Client creates a milestone with a unique ID, specifying freelancer and amount
- Funds are locked on-chain upon creation

### 2. Milestone Approval
- Client approves milestone completion
- Funds are released to the freelancer

### 3. Dispute Management
- Client can mark a milestone as disputed
- Admin reviews and resolves the dispute

### 4. Admin Resolution
- Admin resolves disputes by refunding client or releasing funds to freelancer
- On-chain transparency for all parties

### 5. On-chain Storage
- All milestones stored permanently on Stellar blockchain
- Anyone can verify milestone status

---

## Contract Methods

| Method | Description |
|--------|-------------|
| `init()` | Initialize the contract |
| `create_milestone(milestone_id, freelancer, amount)` | Create and lock a milestone |
| `approve_milestone(milestone_id)` | Client approves, releases funds |
| `dispute_milestone(milestone_id)` | Client raises a dispute |
| `resolve_dispute(milestone_id, client_wins)` | Admin resolves dispute |
| `get_milestone(milestone_id)` | Get milestone details |

---

## Milestone Status

| Status | Description |
|--------|-------------|
| `active` | Milestone created, funds locked |
| `approved` | Client approved, funds released to freelancer |
| `disputed` | Client raised dispute, awaiting resolution |
| `resolved` | Admin has resolved the dispute |

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CA7YWMRVLR5GWK7ILPWGW6XV64Z5IJS65Q74DLQJYI3TWNUN6HQOYD44](https://stellar.expert/explorer/testnet/tx/18105a48a1fedf4a3b6c1ff5be508622baf4cee2e162d95fd92437490b407c59)

![screenshot](https://i.ibb.co/Mx5nt9Ss/image.png)

---

## Future Scopes

### 1. Native Token Support
- Integrate with Stellar native XLM or Soroban Token for fund locking

### 2. Partial Releases
- Allow milestone payments to be split across multiple releases

### 3. Time-based Milestones
- Add deadlines for milestone completion with auto-dispute

### 4. Multi-signature Escrow
- Require both client and freelancer signatures for certain actions

### 5. Frontend dApp
- Build a React or plain HTML/JS interface for easier interaction

### 6. Rating System
- Add freelancer rating after successful milestone completion

---

## Profile

- **Name:** migaoleygg801
