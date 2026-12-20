package kasway

import (
	"crypto/hmac"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/hex"
	"strconv"
	"strings"
	"time"
)

const webhookSignaturePrefix = "sha256="

// ComputeWebhookSignature computes X-Kasway-Signature for a webhook delivery.
func ComputeWebhookSignature(secret, timestamp string, body []byte) string {
	mac := hmac.New(sha256.New, []byte(secret))
	mac.Write([]byte(timestamp))
	mac.Write([]byte("."))
	mac.Write(body)
	return webhookSignaturePrefix + hex.EncodeToString(mac.Sum(nil))
}

// VerifyWebhookSignature validates X-Kasway-Signature in constant time.
// When maxAgeSeconds > 0, timestamps further than maxAgeSeconds from now are rejected.
func VerifyWebhookSignature(secret, timestamp string, body []byte, signature string, maxAgeSeconds int64, now ...int64) bool {
	if secret == "" || timestamp == "" || signature == "" {
		return false
	}
	if !strings.HasPrefix(signature, webhookSignaturePrefix) {
		return false
	}
	providedHex := strings.TrimPrefix(signature, webhookSignaturePrefix)
	if len(providedHex) != 64 || strings.ToLower(providedHex) != providedHex {
		return false
	}
	if _, err := hex.DecodeString(providedHex); err != nil {
		return false
	}

	if maxAgeSeconds > 0 {
		parsed, err := strconv.ParseInt(timestamp, 10, 64)
		if err != nil || parsed < 0 {
			return false
		}
		current := time.Now().Unix()
		if len(now) > 0 {
			current = now[0]
		}
		diff := current - parsed
		if diff < 0 {
			diff = -diff
		}
		if diff > maxAgeSeconds {
			return false
		}
	}

	expectedHex := strings.TrimPrefix(ComputeWebhookSignature(secret, timestamp, body), webhookSignaturePrefix)
	return subtle.ConstantTimeCompare([]byte(providedHex), []byte(expectedHex)) == 1
}
