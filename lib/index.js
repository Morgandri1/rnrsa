"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.generateKeypair = generateKeypair;
exports.encrypt = encrypt;
exports.decrypt = decrypt;
exports.sign = sign;
exports.verify = verify;
const react_native_1 = require("react-native");
const { RnRsa } = react_native_1.NativeModules;
if (!RnRsa) {
    throw new Error('RnRsa native module not found. Make sure react-native-rnrsa is linked.');
}
function generateKeypair(bits = 2048) {
    return RnRsa.generateKeypair(bits);
}
function encrypt(pubPem, plaintext, padding = 'oaep-sha256') {
    return RnRsa.encrypt(pubPem, plaintext, padding);
}
function decrypt(privPem, ciphertext, padding = 'oaep-sha256') {
    return RnRsa.decrypt(privPem, ciphertext, padding);
}
function sign(privPem, message, scheme = 'pkcs1v15-sha256') {
    return RnRsa.sign(privPem, message, scheme);
}
function verify(pubPem, message, signature, scheme = 'pkcs1v15-sha256') {
    return RnRsa.verify(pubPem, message, signature, scheme);
}
