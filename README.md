# react-native-rnrsa

RSA encryption, decryption, signing, and verification for React Native — powered by Rust via FFI because I couldn't get the other RSA libraries to work.

All cryptographic operations run in native Rust (the [`rsa`](https://crates.io/crates/rsa) crate), bridged to iOS via C-ABI and to Android via JNI. Every call is async and dispatched off the main thread.

## Features

- Key generation (PKCS#8 PEM)
- Encrypt / decrypt with OAEP-SHA256 or PKCS1v15 padding
- Sign / verify with PKCS1v15-SHA256 or PSS-SHA256
- iOS and Android support
- Expo config plugin included

## Installation

### Expo

```bash
npx expo install react-native-rnrsa@git:morgandri1/rnrsa
```

Add the plugin to your `app.json`:

```json
{
  "expo": {
    "plugins": ["react-native-rnrsa"]
  }
}
```

Then prebuild and build with a dev client (No expo go, sorry.):

```bash
npx expo prebuild --clean
npx expo run:ios   # or npx expo run:android
```

### Bare React Native

```bash
npm install react-native-rnrsa@git:morgandri1/rnrsa
```

**iOS:**

```bash
cd ios && pod install
```

**Android:** no extra steps because autolinking handles it!

## Building the Rust Libraries from source

Make sure you have rustup and such then run `sh ./build.sh`

For Android, you'll also need the NDK toolchains (`aarch64-linux-android-clang`, etc.) on your `PATH`. See `.cargo/config.toml` for the expected linker names.

## Usage

```typescript
import {
  generateKeypair,
  encrypt,
  decrypt,
  sign,
  verify,
} from 'react-native-rnrsa';

// Generate a 2048-bit RSA keypair
const { publicKey, privateKey } = await generateKeypair(2048);

// Encrypt & decrypt
const ciphertext = await encrypt(publicKey, 'hello world', 'oaep-sha256');
const plaintext = await decrypt(privateKey, ciphertext, 'oaep-sha256');
// plaintext === 'hello world'

// Sign & verify
const signature = await sign(privateKey, 'hello world', 'pss-sha256');
const valid = await verify(publicKey, 'hello world', signature, 'pss-sha256');
// valid === true
```

## API

### `generateKeypair(bits?: number): Promise<KeyPair>`

Generate an RSA keypair. Default key size is 2048 bits.

Returns `{ publicKey: string, privateKey: string }` — both as PEM strings (SPKI for public, PKCS#8 for private).

### `encrypt(pubPem, plaintext, padding?): Promise<string>`

Encrypt a plaintext string. Returns base64-encoded ciphertext.

| Parameter | Type | Default |
|---|---|---|
| `pubPem` | `string` | — |
| `plaintext` | `string` | — |
| `padding` | `'oaep-sha256' \| 'pkcs1v15'` | `'oaep-sha256'` |

### `decrypt(privPem, ciphertext, padding?): Promise<string>`

Decrypt base64-encoded ciphertext. Returns the original plaintext string.

| Parameter | Type | Default |
|---|---|---|
| `privPem` | `string` | — |
| `ciphertext` | `string` | — |
| `padding` | `'oaep-sha256' \| 'pkcs1v15'` | `'oaep-sha256'` |

### `sign(privPem, message, scheme?): Promise<string>`

Sign a message. The message is SHA-256 hashed internally. Returns a base64-encoded signature.

| Parameter | Type | Default |
|---|---|---|
| `privPem` | `string` | — |
| `message` | `string` | — |
| `scheme` | `'pkcs1v15-sha256' \| 'pss-sha256'` | `'pkcs1v15-sha256'` |

### `verify(pubPem, message, signature, scheme?): Promise<boolean>`

Verify a signature against a message. Returns `true` if valid.

| Parameter | Type | Default |
|---|---|---|
| `pubPem` | `string` | — |
| `message` | `string` | — |
| `signature` | `string` | — |
| `scheme` | `'pkcs1v15-sha256' \| 'pss-sha256'` | `'pkcs1v15-sha256'` |

## Architecture

```
src/index.ts          ← JS/TS typed wrapper
    ↓ NativeModules
ios/RnRsa.swift       ← calls C-ABI functions via bridging header
android/RnRsaModule.kt ← calls JNI functions via System.loadLibrary
    ↓
rust-core/src/keys.rs ← Rust inner helpers → rsa crate
```

All native methods dispatch to background threads. The Rust layer returns JSON (`{"ok":...}` or `{"err":"..."}`) which the native modules parse and resolve/reject as Promises.

## License

MIT
