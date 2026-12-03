# CreateAgentTenantResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | [**models::ApiStatus**](APIStatus.md) |  | 
**tenant_id** | **String** | Pass as tenantId on every API and MCP call. | 
**api_key** | **String** | Full-access key for this tenant. Works immediately. Keep it secret. | 
**claim_url** | **String** | Give this to the human. Opening it while logged in attaches the tenant to their account. | 
**expires_at** | **String** | ISO date. The tenant and its key are deleted at this time unless claimed. | 
**api_base_url** | **String** |  | 
**mcp_url** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


