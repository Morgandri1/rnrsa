#import <React/RCTBridgeModule.h>

@interface RCT_EXTERN_MODULE(RnRsa, NSObject)

RCT_EXTERN_METHOD(generateKeypair:(int)bits
                  resolver:(RCTPromiseResolveBlock)resolve
                  rejecter:(RCTPromiseRejectBlock)reject)

RCT_EXTERN_METHOD(encrypt:(NSString *)pubPem
                  plaintext:(NSString *)plaintext
                  padding:(NSString *)padding
                  resolver:(RCTPromiseResolveBlock)resolve
                  rejecter:(RCTPromiseRejectBlock)reject)

RCT_EXTERN_METHOD(decrypt:(NSString *)privPem
                  ciphertext:(NSString *)ciphertext
                  padding:(NSString *)padding
                  resolver:(RCTPromiseResolveBlock)resolve
                  rejecter:(RCTPromiseRejectBlock)reject)

RCT_EXTERN_METHOD(sign:(NSString *)privPem
                  message:(NSString *)message
                  scheme:(NSString *)scheme
                  resolver:(RCTPromiseResolveBlock)resolve
                  rejecter:(RCTPromiseRejectBlock)reject)

RCT_EXTERN_METHOD(verify:(NSString *)pubPem
                  message:(NSString *)message
                  signature:(NSString *)signature
                  scheme:(NSString *)scheme
                  resolver:(RCTPromiseResolveBlock)resolve
                  rejecter:(RCTPromiseRejectBlock)reject)

@end
