package com.rnrsa

import com.facebook.react.bridge.*
import org.json.JSONObject
import java.util.concurrent.Executors

class RnRsaModule(reactContext: ReactApplicationContext) :
    ReactContextBaseJavaModule(reactContext) {

    companion object {
        init {
            System.loadLibrary("rnrsa")
        }
    }

    private val executor = Executors.newCachedThreadPool()

    override fun getName(): String = "RnRsa"

    private external fun nativeGenerateKeypair(bits: Int): String
    private external fun nativeEncrypt(pubPem: String, plaintext: String, padding: String): String
    private external fun nativeDecrypt(privPem: String, ciphertext: String, padding: String): String
    private external fun nativeSign(privPem: String, message: String, scheme: String): String
    private external fun nativeVerify(pubPem: String, message: String, signature: String, scheme: String): String

    private fun resolveJson(json: String, promise: Promise) {
        val obj = JSONObject(json)
        when {
            obj.has("ok") -> {
                val ok = obj.get("ok")
                when (ok) {
                    is JSONObject -> {
                        val map = Arguments.createMap()
                        val keys = ok.keys()
                        while (keys.hasNext()) {
                            val key = keys.next()
                            map.putString(key, ok.getString(key))
                        }
                        promise.resolve(map)
                    }
                    is Boolean -> promise.resolve(ok)
                    else -> promise.resolve(ok.toString())
                }
            }
            obj.has("err") -> promise.reject("RNRSA_ERROR", obj.getString("err"))
            else -> promise.reject("RNRSA_ERROR", "unexpected response")
        }
    }

    @ReactMethod
    fun generateKeypair(bits: Int, promise: Promise) {
        executor.execute {
            try {
                resolveJson(nativeGenerateKeypair(bits), promise)
            } catch (e: Exception) {
                promise.reject("RNRSA_ERROR", e.message, e)
            }
        }
    }

    @ReactMethod
    fun encrypt(pubPem: String, plaintext: String, padding: String, promise: Promise) {
        executor.execute {
            try {
                resolveJson(nativeEncrypt(pubPem, plaintext, padding), promise)
            } catch (e: Exception) {
                promise.reject("RNRSA_ERROR", e.message, e)
            }
        }
    }

    @ReactMethod
    fun decrypt(privPem: String, ciphertext: String, padding: String, promise: Promise) {
        executor.execute {
            try {
                resolveJson(nativeDecrypt(privPem, ciphertext, padding), promise)
            } catch (e: Exception) {
                promise.reject("RNRSA_ERROR", e.message, e)
            }
        }
    }

    @ReactMethod
    fun sign(privPem: String, message: String, scheme: String, promise: Promise) {
        executor.execute {
            try {
                resolveJson(nativeSign(privPem, message, scheme), promise)
            } catch (e: Exception) {
                promise.reject("RNRSA_ERROR", e.message, e)
            }
        }
    }

    @ReactMethod
    fun verify(pubPem: String, message: String, signature: String, scheme: String, promise: Promise) {
        executor.execute {
            try {
                resolveJson(nativeVerify(pubPem, message, signature, scheme), promise)
            } catch (e: Exception) {
                promise.reject("RNRSA_ERROR", e.message, e)
            }
        }
    }
}
