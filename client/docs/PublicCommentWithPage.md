# PublicCommentWithPage

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**_id** | **String** |  | 
**user_id** | Option<**String**> |  | [optional]
**commenter_name** | **String** |  | 
**commenter_link** | Option<**String**> |  | [optional]
**comment_html** | **String** |  | 
**parent_id** | Option<**String**> |  | [optional]
**date** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | 
**votes** | Option<**i32**> |  | [optional]
**votes_up** | Option<**i32**> |  | [optional]
**votes_down** | Option<**i32**> |  | [optional]
**verified** | **bool** |  | 
**avatar_src** | Option<**String**> |  | [optional]
**has_images** | Option<**bool**> |  | [optional]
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
**requires_verification** | Option<**bool**> |  | [optional]
**edit_key** | Option<**String**> |  | [optional]
**approved** | Option<**bool**> |  | [optional]
**tenant_id** | Option<**String**> |  | [optional]
**url_id** | Option<**String**> |  | [optional]
**url** | Option<**String**> |  | [optional]
**page_title** | Option<**String**> |  | [optional]
**is_blocked** | Option<**bool**> |  | [optional]
**is_flagged** | Option<**bool**> |  | [optional]
**is_voted_up** | Option<**bool**> |  | [optional]
**is_voted_down** | Option<**bool**> |  | [optional]
**my_vote_id** | Option<**String**> |  | [optional]
**my_poll_votes** | Option<**Vec<String>**> | Ids of the options the current viewer voted for on this comment's poll. Only set when polls are enabled and they have voted. | [optional]
**is_unread** | Option<**bool**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


