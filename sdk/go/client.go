package kasway

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"strings"
)

// DefaultBaseURL is the default Kasway sandbox API base URL.
const DefaultBaseURL = "https://api-sandbox.kasway.xyz/api"

// Option configures a Client.
type Option func(*Client)

// WithBaseURL overrides the API base URL.
func WithBaseURL(baseURL string) Option {
	return func(c *Client) { c.baseURL = strings.TrimRight(baseURL, "/") }
}

// WithBearerToken configures the Authorization Bearer token.
func WithBearerToken(token string) Option {
	return func(c *Client) { c.bearerToken = token }
}

// WithInternalToken configures the x-internal-api-token header.
func WithInternalToken(token string) Option {
	return func(c *Client) { c.internalToken = token }
}

// WithHTTPClient configures a custom HTTP client.
func WithHTTPClient(httpClient *http.Client) Option {
	return func(c *Client) {
		if httpClient != nil {
			c.httpClient = httpClient
		}
	}
}

// APIError represents a non-2xx response from the Kasway API.
type APIError struct {
	Status  int
	Message string
	Code    string
	RawBody string
}

func (e *APIError) Error() string {
	if e.Code != "" {
		return fmt.Sprintf("kasway api error (%d %s): %s", e.Status, e.Code, e.Message)
	}
	return fmt.Sprintf("kasway api error (%d): %s", e.Status, e.Message)
}

// Client calls the Kasway API using tag-grouped services generated from OpenAPI 3.1.
type Client struct {
	baseURL       string
	bearerToken   string
	internalToken string
	httpClient    *http.Client

	ApiKeys       *ApiKeysService
	Account       *AccountService
	Admin         *AdminService
	Arbitration   *ArbitrationService
	Auth          *AuthService
	Checkout      *CheckoutService
	Explorer      *ExplorerService
	Internal      *InternalService
	Invoices      *InvoicesService
	PaymentLinks  *PaymentLinksService
	Public        *PublicService
	Stores        *StoresService
	Subscriptions *SubscriptionsService
	Webhooks      *WebhooksService
}

// NewClient constructs a configured Kasway API client.
func NewClient(opts ...Option) *Client {
	c := &Client{
		baseURL:    DefaultBaseURL,
		httpClient: http.DefaultClient,
	}
	for _, opt := range opts {
		if opt != nil {
			opt(c)
		}
	}
	c.initServices()
	return c
}

// Do executes an HTTP request against the Kasway API and decodes JSON into out if provided.
func (c *Client) Do(ctx context.Context, method, path string, query map[string]string, body any, out any) error {
	if !strings.HasPrefix(path, "/") {
		path = "/" + path
	}
	fullURL := c.baseURL + path
	if len(query) > 0 {
		q := url.Values{}
		for k, v := range query {
			if v == "" {
				continue
			}
			q.Set(k, v)
		}
		if encoded := q.Encode(); encoded != "" {
			fullURL += "?" + encoded
		}
	}

	var reader io.Reader
	if body != nil {
		payload, err := json.Marshal(body)
		if err != nil {
			return fmt.Errorf("encode request body: %w", err)
		}
		reader = bytes.NewReader(payload)
	}

	req, err := http.NewRequestWithContext(ctx, method, fullURL, reader)
	if err != nil {
		return err
	}
	req.Header.Set("Accept", "application/json")
	if body != nil {
		req.Header.Set("Content-Type", "application/json")
	}
	if c.bearerToken != "" {
		req.Header.Set("Authorization", "Bearer "+c.bearerToken)
	}
	if c.internalToken != "" {
		req.Header.Set("x-internal-api-token", c.internalToken)
	}

	resp, err := c.httpClient.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()

	raw, err := io.ReadAll(resp.Body)
	if err != nil {
		return err
	}

	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		apiErr := &APIError{
			Status:  resp.StatusCode,
			Message: fmt.Sprintf("HTTP %d", resp.StatusCode),
			RawBody: string(raw),
		}
		var parsed struct {
			Message string `json:"message"`
			Code    string `json:"code"`
		}
		if err := json.Unmarshal(raw, &parsed); err == nil && parsed.Message != "" {
			apiErr.Message = parsed.Message
			apiErr.Code = parsed.Code
		} else if trimmed := strings.TrimSpace(string(raw)); trimmed != "" {
			if len(trimmed) > 200 {
				trimmed = trimmed[:200]
			}
			apiErr.Message = trimmed
		}
		return apiErr
	}

	if out == nil || resp.StatusCode == http.StatusNoContent || len(bytes.TrimSpace(raw)) == 0 {
		return nil
	}
	return json.Unmarshal(raw, out)
}
