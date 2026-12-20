package kasway

import (
	"context"
	"errors"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
)

func TestClientRequestAndErrors(t *testing.T) {
	var lastPath, lastQuery, lastAuth, lastInternal string
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		lastPath = r.URL.RawPath
		if lastPath == "" {
			lastPath = r.URL.Path
		}
		lastQuery = r.URL.RawQuery
		lastAuth = r.Header.Get("Authorization")
		lastInternal = r.Header.Get("x-internal-api-token")

		if strings.Contains(r.URL.Path, "json-err") {
			w.Header().Set("Content-Type", "application/json")
			w.WriteHeader(http.StatusUnprocessableEntity)
			_, _ = w.Write([]byte(`{"message":"Invoice expired","code":"invoice_expired"}`))
			return
		}
		if strings.Contains(r.URL.Path, "html-err") {
			w.Header().Set("Content-Type", "text/html")
			w.WriteHeader(http.StatusBadGateway)
			_, _ = w.Write([]byte(`<html>502 Bad Gateway</html>`))
			return
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = w.Write([]byte(`{"ok":true}`))
	}))
	defer srv.Close()

	client := NewClient(
		WithBaseURL(srv.URL+"/api///"),
		WithBearerToken("kwt_test"),
		WithInternalToken("internal_secret"),
	)

	if _, err := client.Public.GetNetworksByNetwork(context.Background(), "tn 10/a"); err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if lastPath != "/api/networks/tn%2010%2Fa" {
		t.Fatalf("unexpected escaped path: %s", lastPath)
	}
	if lastAuth != "Bearer kwt_test" {
		t.Fatalf("unexpected Authorization header: %s", lastAuth)
	}
	if lastInternal != "internal_secret" {
		t.Fatalf("unexpected internal token header: %s", lastInternal)
	}

	var out map[string]any
	if err := client.Do(context.Background(), "GET", "stores", map[string]string{"page": "2", "empty": ""}, nil, &out); err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if lastQuery != "page=2" {
		t.Fatalf("expected empty query skipped, got: %s", lastQuery)
	}

	err := client.Do(context.Background(), "GET", "/json-err", nil, nil, nil)
	var apiErr *APIError
	if !errors.As(err, &apiErr) || apiErr.Status != 422 || apiErr.Code != "invoice_expired" || apiErr.Message != "Invoice expired" {
		t.Fatalf("unexpected JSON APIError: %#v", err)
	}

	err = client.Do(context.Background(), "GET", "/html-err", nil, nil, nil)
	if !errors.As(err, &apiErr) || apiErr.Status != 502 || !strings.Contains(apiErr.RawBody, "502 Bad Gateway") {
		t.Fatalf("unexpected HTML APIError: %#v", err)
	}
}

func TestVerifyWebhookSignature(t *testing.T) {
	secret := "whsec_test_123"
	ts := "1700000000"
	body := []byte(`{"event":"invoice.paid","id":"inv_1"}`)
	sig := ComputeWebhookSignature(secret, ts, body)

	if !VerifyWebhookSignature(secret, ts, body, sig, 300, 1700000120) {
		t.Fatal("expected valid signature to pass")
	}

	cases := []struct {
		name      string
		secret    string
		ts        string
		body      []byte
		sig       string
		maxAge    int64
		now       int64
	}{
		{"tampered body", secret, ts, append(append([]byte{}, body...), ' '), sig, 0, 0},
		{"wrong secret", "wrong", ts, body, sig, 0, 0},
		{"missing prefix", secret, ts, body, strings.TrimPrefix(sig, "sha256="), 0, 0},
		{"uppercase hex", secret, ts, body, "sha256=" + strings.ToUpper(strings.TrimPrefix(sig, "sha256=")), 0, 0},
		{"wrong length", secret, ts, body, "sha256=deadbeef", 0, 0},
		{"bad timestamp", secret, "abc", body, ComputeWebhookSignature(secret, "abc", body), 300, 1700000000},
		{"expired timestamp", secret, ts, body, sig, 300, 1700000500},
	}

	for _, tc := range cases {
		if VerifyWebhookSignature(tc.secret, tc.ts, tc.body, tc.sig, tc.maxAge, tc.now) {
			t.Fatalf("expected case %q to fail closed", tc.name)
		}
	}
}
