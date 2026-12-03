# ApiBatchJob

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**page_migration_undo_result** | Option<[**models::PageMigrationUndoCounts**](PageMigrationUndoCounts.md)> |  | [optional]
**undo_id** | Option<**String**> | migrate-pages: set once the job has finished. Pass to POST /api/v1/pages/migrations/{undoId}/undo within 90 days. undo-page-migration: the migration being undone. | [optional]
**page_migration_results** | Option<[**Vec<models::ApiBatchJobPageMigrationResultsInner>**](APIBatchJobPageMigrationResultsInner.md)> | migrate-pages: one entry per finished migration, in request order. | [optional]
**total_count** | Option<**i32**> | Total work, when known up front. | [optional]
**processed_count** | **i32** | Work done so far. The unit depends on the type: migrations finished for migrate-pages, records restored for undo-page-migration, rows for imports and exports. | 
**completed_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**created_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**status** | **String** | requested, running, success or failed. | 
**r#type** | **String** | For example migrate-pages, undo-page-migration, export, import. | 
**id** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


