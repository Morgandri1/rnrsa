import Foundation

@objc(RnRsa)
class RnRsa: NSObject {

    @objc static func requiresMainQueueSetup() -> Bool { false }

    private func parseResult(_ ptr: UnsafeMutablePointer<CChar>?) throws -> Any {
        guard let ptr = ptr else {
            throw NSError(domain: "RnRsa", code: 1, userInfo: [NSLocalizedDescriptionKey: "null pointer from native"])
        }
        defer { rnrsa_free_string(ptr) }

        let json = String(cString: ptr)
        guard let data = json.data(using: .utf8),
              let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw NSError(domain: "RnRsa", code: 2, userInfo: [NSLocalizedDescriptionKey: "invalid JSON"])
        }

        if let ok = obj["ok"] {
            return ok
        }
        if let err = obj["err"] as? String {
            throw NSError(domain: "RnRsa", code: 3, userInfo: [NSLocalizedDescriptionKey: err])
        }
        throw NSError(domain: "RnRsa", code: 4, userInfo: [NSLocalizedDescriptionKey: "unexpected response"])
    }

    @objc func generateKeypair(_ bits: Int,
                                resolver resolve: @escaping RCTPromiseResolveBlock,
                                rejecter reject: @escaping RCTPromiseRejectBlock) {
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                let result = try self.parseResult(rnrsa_generate_keypair(UInt32(bits)))
                resolve(result)
            } catch {
                reject("RNRSA_ERROR", error.localizedDescription, error)
            }
        }
    }

    @objc func encrypt(_ pubPem: String,
                       plaintext: String,
                       padding: String,
                       resolver resolve: @escaping RCTPromiseResolveBlock,
                       rejecter reject: @escaping RCTPromiseRejectBlock) {
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                let result = try self.parseResult(rnrsa_encrypt(pubPem, plaintext, padding))
                resolve(result)
            } catch {
                reject("RNRSA_ERROR", error.localizedDescription, error)
            }
        }
    }

    @objc func decrypt(_ privPem: String,
                       ciphertext: String,
                       padding: String,
                       resolver resolve: @escaping RCTPromiseResolveBlock,
                       rejecter reject: @escaping RCTPromiseRejectBlock) {
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                let result = try self.parseResult(rnrsa_decrypt(privPem, ciphertext, padding))
                resolve(result)
            } catch {
                reject("RNRSA_ERROR", error.localizedDescription, error)
            }
        }
    }

    @objc func sign(_ privPem: String,
                    message: String,
                    scheme: String,
                    resolver resolve: @escaping RCTPromiseResolveBlock,
                    rejecter reject: @escaping RCTPromiseRejectBlock) {
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                let result = try self.parseResult(rnrsa_sign(privPem, message, scheme))
                resolve(result)
            } catch {
                reject("RNRSA_ERROR", error.localizedDescription, error)
            }
        }
    }

    @objc func verify(_ pubPem: String,
                      message: String,
                      signature: String,
                      scheme: String,
                      resolver resolve: @escaping RCTPromiseResolveBlock,
                      rejecter reject: @escaping RCTPromiseRejectBlock) {
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                let result = try self.parseResult(rnrsa_verify(pubPem, message, signature, scheme))
                resolve(result)
            } catch {
                reject("RNRSA_ERROR", error.localizedDescription, error)
            }
        }
    }
}
