# PubSubComment

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**_id** | **String** |  | 
**tenant_id** | **String** |  | 
**user_id** | Option<**String**> |  | [optional]
**url_id** | **String** |  | 
**commenter_name** | **String** |  | 
**commenter_link** | Option<**String**> |  | [optional]
**comment_html** | **String** |  | 
**comment** | **String** |  | 
**parent_id** | Option<**String**> |  | [optional]
**votes** | Option<**i32**> |  | [optional]
**votes_up** | Option<**i32**> |  | [optional]
**votes_down** | Option<**i32**> |  | [optional]
**verified** | **bool** |  | 
**avatar_src** | Option<**String**> |  | [optional]
**has_images** | Option<**bool**> |  | [optional]
**has_links** | Option<**bool**> |  | [optional]
**is_by_admin** | Option<**bool**> |  | [optional]
**is_by_moderator** | Option<**bool**> |  | [optional]
**is_pinned** | Option<**bool**> |  | [optional]
**is_locked** | Option<**bool**> |  | [optional]
**display_label** | Option<**String**> |  | [optional]
**rating** | Option<**f64**> |  | [optional]
**badges** | Option<[**Vec<models::CommentUserBadgeInfo>**](CommentUserBadgeInfo.md)> |  | [optional]
**view_count** | Option<**i64**> |  | [optional]
**is_deleted** | Option<**bool**> |  | [optional]
**is_deleted_user** | Option<**bool**> |  | [optional]
**is_spam** | Option<**bool**> |  | [optional]
**anon_user_id** | Option<**String**> |  | [optional]
**feedback_ids** | Option<**Vec<String>**> |  | [optional]
**poll** | Option<[**models::CommentPoll**](CommentPoll.md)> |  | [optional]
**flag_count** | Option<**i32**> |  | [optional]
**domain** | Option<**String**> |  | [optional]
**url** | **String** |  | 
**page_title** | Option<**String**> |  | [optional]
**expire_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**reviewed** | Option<**bool**> |  | [optional]
**has_code** | Option<**bool**> |  | [optional]
**approved** | **bool** |  | 
**locale** | Option<**String**> |  | 
**is_banned_user** | Option<**bool**> |  | [optional]
**group_ids** | Option<**Vec<String>**> |  | [optional]
**is_live** | Option<**bool**> |  | [optional]
**hidden** | Option<**bool**> |  | [optional]
**date** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


