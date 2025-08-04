# Rust Metamask API

This is a proof-of-concept REST API written in Rust using Axum and MongoDB, designed to create and update users authenticated via MetaMask.

## Features

- Create user with Ethereum address and signature
- Connected to MongoDB
- Runs with Docker Compose

## Run

```bash
docker-compose up --build
```

The API will be available at `http://localhost:3000/users`.

## Example Request

```json
POST /users
{
  "address": "0xYourEthereumAddress",
  "signature": "signed_message"
}
```