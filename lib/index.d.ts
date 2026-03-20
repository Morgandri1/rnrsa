export type Padding = 'oaep-sha256' | 'pkcs1v15';
export type SignScheme = 'pkcs1v15-sha256' | 'pss-sha256';
export interface KeyPair {
    publicKey: string;
    privateKey: string;
}
export declare function generateKeypair(bits?: number): Promise<KeyPair>;
export declare function encrypt(pubPem: string, plaintext: string, padding?: Padding): Promise<string>;
export declare function decrypt(privPem: string, ciphertext: string, padding?: Padding): Promise<string>;
export declare function sign(privPem: string, message: string, scheme?: SignScheme): Promise<string>;
export declare function verify(pubPem: string, message: string, signature: string, scheme?: SignScheme): Promise<boolean>;
