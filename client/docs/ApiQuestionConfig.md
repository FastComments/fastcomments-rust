# ApiQuestionConfig

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**tenant_id** | **String** |  | 
**name** | **String** |  | 
**question** | **String** |  | 
**help_text** | Option<**String**> |  | [optional]
**created_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**created_by** | Option<**String**> |  | [optional]
**used_count** | Option<**f64**> |  | [optional]
**last_used** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**r#type** | **String** | One of nps, slider, star, thumbs, choice, multi, emoji, scale. Answers: nps 0-10, slider min-max, star 1-numStars, thumbs 1 (up) or 0 (down), choice = option index, multi = option indexes (values), emoji/scale = option index + 1. | 
**num_stars** | Option<**f64**> |  | [optional]
**min** | Option<**f64**> |  | [optional]
**max** | Option<**f64**> |  | [optional]
**default_value** | Option<**f64**> |  | [optional]
**label_negative** | Option<**String**> |  | [optional]
**label_positive** | Option<**String**> |  | [optional]
**custom_options** | Option<[**Vec<models::ApiQuestionConfigOption>**](APIQuestionConfigOption.md)> | Option labels for choice, multi, emoji and scale questions. | [optional]
**sub_question_ids** | Option<**Vec<String>**> |  | [optional]
**always_show_sub_questions** | Option<**bool**> |  | [optional]
**sub_question_conditions** | Option<[**Vec<models::SubQuestionCondition>**](SubQuestionCondition.md)> | Sub-questions listed here only show when this question's answer matches. Others always show. | [optional]
**comment_box_condition** | Option<[**models::QuestionCondition**](QuestionCondition.md)> | When set, the comment box only shows when this question's answer matches. | [optional]
**comment_box_prompt** | Option<**String**> | Placeholder for the comment box when commentBoxCondition reveals it. | [optional]
**reporting_order** | Option<**f64**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


