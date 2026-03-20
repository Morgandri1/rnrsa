import { NativeModules } from 'react-native';

const { RnRsa } = NativeModules;

if (!RnRsa) {
  throw new Error(
    `RnRsa native module not found. Follow the linking steps for your setup:

Expo (managed):
  1. npx expo install react-native-rnrsa
  2. Add "react-native-rnrsa" to the "plugins" array in app.json
  3. npx expo prebuild --clean
  4. Build with EAS or locally (Expo Go is not supported — use a dev client)

Bare React Native (iOS):
  1. npm install react-native-rnrsa
  2. cd rust-core && ./build-ios.sh
  3. cd ios && pod install
  4. Rebuild the app

Bare React Native (Android):
  1. npm install react-native-rnrsa
  2. cd rust-core && ./build-android.sh
  3. Rebuild the app

Note: This module contains native Rust code. The Rust xcframework (iOS) and
.so libraries (Android) must be built before the app can link. See build-ios.sh
and build-android.sh in the react-native-rnrsa/rust-core directory.`
  );
}

export type Padding = 'oaep-sha256' | 'pkcs1v15';
export type SignScheme = 'pkcs1v15-sha256' | 'pss-sha256';

export interface KeyPair {
  publicKey: string;
  privateKey: string;
}

export function generateKeypair(bits: number = 2048): Promise<KeyPair> {
  return RnRsa.generateKeypair(bits);
}

export function encrypt(
  pubPem: string,
  plaintext: string,
  padding: Padding = 'oaep-sha256'
): Promise<string> {
  return RnRsa.encrypt(pubPem, plaintext, padding);
}

export function decrypt(
  privPem: string,
  ciphertext: string,
  padding: Padding = 'oaep-sha256'
): Promise<string> {
  return RnRsa.decrypt(privPem, ciphertext, padding);
}

export function sign(
  privPem: string,
  message: string,
  scheme: SignScheme = 'pkcs1v15-sha256'
): Promise<string> {
  return RnRsa.sign(privPem, message, scheme);
}

export function verify(
  pubPem: string,
  message: string,
  signature: string,
  scheme: SignScheme = 'pkcs1v15-sha256'
): Promise<boolean> {
  return RnRsa.verify(pubPem, message, signature, scheme);
}
