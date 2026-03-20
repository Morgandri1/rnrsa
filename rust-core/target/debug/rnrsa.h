#ifndef RNRSA_H
#define RNRSA_H

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * Free a string returned by any rnrsa_* function.
 */
void rnrsa_free_string(char *ptr);

char *rnrsa_generate_keypair(uint32_t bits);

char *rnrsa_encrypt(const char *pub_pem, const char *plaintext, const char *padding);

char *rnrsa_decrypt(const char *priv_pem, const char *ciphertext, const char *padding);

char *rnrsa_sign(const char *priv_pem, const char *message, const char *scheme);

char *rnrsa_verify(const char *pub_pem,
                   const char *message,
                   const char *signature,
                   const char *scheme);

#endif  /* RNRSA_H */
