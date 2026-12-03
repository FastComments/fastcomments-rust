# PageMigrationUndoCounts

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**restored** | **i32** | Records put back to their pre-migration values. | 
**skipped** | **i32** | Records left alone because they changed after the migration, or no longer exist. | 
**not_restorable** | **i32** | Records a page merge or duplicate cleanup deleted during the migration. These cannot be brought back. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


