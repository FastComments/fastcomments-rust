# CreateQuestionConfigBody

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** |  | 
**question** | **String** |  | 
**help_text** | Option<**String**> |  | [optional]
**r#type** | **String** | One of nps, slider, star, thumbs, choice, multi, emoji, scale. choice, multi, emoji and scale take their labels from customOptions (choice/multi 2-20 options, emoji/scale 3-7). | 
**num_stars** | Option<**f64**> |  | [optional]
**min** | Option<**f64**> |  | [optional]
**max** | Option<**f64**> |  | [optional]
**default_value** | Option<**f64**> |  | [optional]
**label_negative** | Option<**String**> |  | [optional]
**label_positive** | Option<**String**> |  | [optional]
**custom_options** | Option<[**Vec<models::CreateQuestionConfigBodyCustomOptionsInner>**](CreateQuestionConfigBodyCustomOptionsInner.md)> |  | [optional]
**sub_question_ids** | Option<**Vec<String>**> |  | [optional]
**always_show_sub_questions** | Option<**bool**> |  | [optional]
**sub_question_conditions** | Option<[**Vec<models::SubQuestionCondition>**](SubQuestionCondition.md)> | Show a sub-question only when this question's answer matches its rule. | [optional]
**comment_box_condition** | Option<[**models::QuestionCondition**](QuestionCondition.md)> |  | [optional]
**comment_box_prompt** | Option<**String**> | Comment box placeholder when commentBoxCondition reveals it. | [optional]
**reporting_order** | **f64** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


