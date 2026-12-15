declare module 'zaun:bot/types@1.3.0' {
  /**
   * A Zaun id: base64url without padding (22 characters for 16-byte ids).
   */
  export type Id = string;
  /**
   * Milliseconds since the Unix epoch.
   */
  export type Timestamp = bigint;
  /**
   * A permission bitfield (permissions.md §1).
   */
  export type Permissions = bigint;
  /**
   * What the host refused, mirroring the protocol's error codes (§11).
   */
  export interface HostError {
    /**
     * `FORBIDDEN`, `NOT_FOUND`, `BAD_REQUEST`, `RATE_LIMITED`, `CONFLICT`,
     * `PAYLOAD_TOO_LARGE`, `NOT_GRANTED` (a capability the bot lacks), `UNSUPPORTED`
     * (this host does not implement the call or this case of it yet), ...
     */
    code: string,
    /**
     * The `reason` or `field` the host gave, if any.
     */
    detail?: string,
    /**
     * For `RATE_LIMITED` and `BUSY`.
     */
    retryAfterMs?: bigint,
  }
  /**
   * ---- community objects ------------------------------------------------------------
   */
  export interface Member {
    memberId: Id,
    displayName: string,
    roleIds: Array<Id>,
    joinedAt: Timestamp,
    /**
     * Present only for bots.
     */
    botId?: Id,
    /**
     * The voice channel the member is in, if any and if the bot can see that channel.
     * Always filled for an interaction's invoker, so `/play` can join the caller.
     */
    voiceChannel?: Id,
    /**
     * The member's custom status text (`member.status.set`), until it expires.
     */
    statusText?: string,
    /**
     * The custom status emoji.
     */
    statusEmoji?: string,
  }
  export interface Role {
    roleId: Id,
    name: string,
    color?: number,
    position: number,
    permissions: Permissions,
    /**
     * Set on a bot's managed role.
     */
    managedBy?: Id,
  }
  /**
   * A channel's message retention (specification §8.2): messages older than `max-age-s`
   * seconds, and the oldest beyond the newest `max-count`, are deleted by the host. A bot
   * that keeps message content drops what the host deleted (`messages-bulk-deleted`).
   */
  export interface Retention {
    maxAgeS?: bigint,
    maxCount?: bigint,
  }
  export interface Channel {
    channelId: Id,
    name: string,
    /**
     * `text`, `announcement`, `voice`, `category`, `dm`, ...
     */
    kind: string,
    topic?: string,
    parentId?: Id,
    position: number,
    /**
     * A `dm` channel's two members (the bot and the person); empty otherwise.
     */
    participants: Array<Id>,
    /**
     * The channel's retention, when it has one.
     */
    retention?: Retention,
  }
  /**
   * Whom a permission override applies to: a role (`@everyone` is the role
   * `AAAAAAAAAAAAAAAAAAAAAA`) or one member.
   */
  export type OverrideTarget = OverrideTargetRole | OverrideTargetMember;
  export interface OverrideTargetRole {
    tag: 'role',
    val: Id,
  }
  export interface OverrideTargetMember {
    tag: 'member',
    val: Id,
  }
  /**
   * A permission override on a channel or a category (specification §8.2, permissions
   * §2.2): bits allowed and denied to its target there, over what its roles give. Only
   * channel-scoped bits, never the same bit in both.
   */
  export interface PermissionOverride {
    target: OverrideTarget,
    allow: Permissions,
    deny: Permissions,
  }
  /**
   * A channel to create (`channel.create`, specification §8.2); an end-to-end encrypted
   * one with `channels.create-encrypted` (1.3.0).
   */
  export interface NewChannel {
    /**
     * `text`, `announcement`, `voice` or `category`.
     */
    kind: string,
    /**
     * 1-100 characters.
     */
    name: string,
    /**
     * Up to 1 024 characters.
     */
    topic?: string,
    /**
     * The category it goes in; a category has none.
     */
    parentId?: Id,
    /**
     * Its position among its siblings; `none`: last.
     */
    position?: number,
    /**
     * Seconds between a member's messages, 0-21 600.
     */
    slowmodeS?: number,
    /**
     * Its own overrides. `none`: under a category it follows the category's; an
     * announcement channel denies `SEND_MESSAGES` to `@everyone`.
     */
    overrides?: Array<PermissionOverride>,
  }
  /**
   * What `channel.update` changes; `none` leaves a field as it is.
   */
  export interface ChannelEdit {
    /**
     * 1-100 characters.
     */
    name?: string,
    /**
     * `some(none)` clears it.
     */
    topic: Option<string | undefined>,
    /**
     * `some(none)` moves the channel to the top level.
     */
    parentId: Option<Id | undefined>,
    slowmodeS?: number,
    /**
     * A locked channel takes the sending bits from everyone without `MANAGE_CHANNELS`.
     */
    locked?: boolean,
    /**
     * `some(true)` takes the category's overrides again, replacing the channel's own.
     */
    syncWithParent?: boolean,
  }
  export interface Attachment {
    attachmentId: Id,
    name: string,
    size: bigint,
    mime: string,
    /**
     * base64url SHA3-256.
     */
    sha3256: string,
  }
  /**
   * ---- embeds (§8.5) ----------------------------------------------------------------
   */
  export interface EmbedAuthor {
    name: string,
    url?: string,
    icon?: Id,
  }
  export interface EmbedFooter {
    text: string,
    icon?: Id,
  }
  export interface EmbedField {
    name: string,
    value: string,
    inline: boolean,
  }
  export interface Embed {
    title?: string,
    description?: string,
    /**
     * `https://` only.
     */
    url?: string,
    color?: number,
    timestamp?: Timestamp,
    author?: EmbedAuthor,
    footer?: EmbedFooter,
    /**
     * Attachment ids of the same message, never URLs.
     */
    image?: Id,
    thumbnail?: Id,
    fields: Array<EmbedField>,
  }
  /**
   * ---- components (§8.14) -----------------------------------------------------------
   * Button styles 1-5; premium (6) is not supported.
   * # Variants
   * 
   * ## `"primary"`
   * 
   * ## `"secondary"`
   * 
   * ## `"success"`
   * 
   * ## `"danger"`
   * 
   * ## `"link"`
   */
  export type ButtonStyle = "primary" | "secondary" | "success" | "danger" | "link";
  /**
   * Type 2.
   */
  export interface Button {
    id?: number,
    style: ButtonStyle,
    label?: string,
    /**
     * A Unicode emoji.
     */
    emoji?: string,
    /**
     * Styles 1-4.
     */
    customId?: string,
    /**
     * Style 5 only: an `https://` link, opened after the reader confirms.
     */
    url?: string,
    disabled: boolean,
  }
  export interface SelectOption {
    label: string,
    value: string,
    description?: string,
    emoji?: string,
    isDefault: boolean,
  }
  /**
   * Type 3.
   */
  export interface StringSelect {
    id?: number,
    customId: string,
    options: Array<SelectOption>,
    placeholder?: string,
    minValues?: number,
    maxValues?: number,
    /**
     * In a modal.
     */
    required?: boolean,
    disabled: boolean,
  }
  /**
   * Types 5 (user), 6 (role), 7 (mentionable), 8 (channel).
   * # Variants
   * 
   * ## `"user"`
   * 
   * ## `"role"`
   * 
   * ## `"mentionable"`
   * 
   * ## `"channel"`
   */
  export type EntityKind = "user" | "role" | "mentionable" | "channel";
  /**
   * # Variants
   * 
   * ## `"user"`
   * 
   * ## `"role"`
   * 
   * ## `"channel"`
   */
  export type DefaultValueKind = "user" | "role" | "channel";
  export interface DefaultValue {
    id: Id,
    kind: DefaultValueKind,
  }
  export interface EntitySelect {
    id?: number,
    kind: EntityKind,
    customId: string,
    placeholder?: string,
    minValues?: number,
    maxValues?: number,
    defaultValues: Array<DefaultValue>,
    /**
     * Channel select only.
     */
    channelTypes: Array<string>,
    required?: boolean,
    disabled: boolean,
  }
  export type RowItem = RowItemButton | RowItemStringSelect | RowItemEntitySelect;
  export interface RowItemButton {
    tag: 'button',
    val: Button,
  }
  export interface RowItemStringSelect {
    tag: 'string-select',
    val: StringSelect,
  }
  export interface RowItemEntitySelect {
    tag: 'entity-select',
    val: EntitySelect,
  }
  /**
   * Type 1: up to 5 buttons, or one select.
   */
  export interface ActionRow {
    id?: number,
    components: Array<RowItem>,
  }
  /**
   * Type 10.
   */
  export interface TextDisplay {
    id?: number,
    content: string,
  }
  /**
   * Type 11: an image attachment of the same message.
   */
  export interface Thumbnail {
    id?: number,
    media: Id,
    description?: string,
    spoiler: boolean,
  }
  export type SectionAccessory = SectionAccessoryButton | SectionAccessoryThumbnail;
  export interface SectionAccessoryButton {
    tag: 'button',
    val: Button,
  }
  export interface SectionAccessoryThumbnail {
    tag: 'thumbnail',
    val: Thumbnail,
  }
  /**
   * Type 9: 1-3 text displays and an accessory.
   */
  export interface Section {
    id?: number,
    components: Array<TextDisplay>,
    accessory: SectionAccessory,
  }
  export interface MediaItem {
    media: Id,
    description?: string,
    spoiler: boolean,
  }
  /**
   * Type 12: 1-10 items.
   */
  export interface MediaGallery {
    id?: number,
    items: Array<MediaItem>,
  }
  /**
   * Type 13.
   */
  export interface File {
    id?: number,
    file: Id,
    spoiler: boolean,
  }
  /**
   * # Variants
   * 
   * ## `"small"`
   * 
   * ## `"large"`
   */
  export type SeparatorSpacing = "small" | "large";
  /**
   * Type 14.
   */
  export interface Separator {
    id?: number,
    divider: boolean,
    spacing: SeparatorSpacing,
  }
  export type ContainerChild = ContainerChildActionRow | ContainerChildTextDisplay | ContainerChildSection | ContainerChildMediaGallery | ContainerChildFile | ContainerChildSeparator;
  export interface ContainerChildActionRow {
    tag: 'action-row',
    val: ActionRow,
  }
  export interface ContainerChildTextDisplay {
    tag: 'text-display',
    val: TextDisplay,
  }
  export interface ContainerChildSection {
    tag: 'section',
    val: Section,
  }
  export interface ContainerChildMediaGallery {
    tag: 'media-gallery',
    val: MediaGallery,
  }
  export interface ContainerChildFile {
    tag: 'file',
    val: File,
  }
  export interface ContainerChildSeparator {
    tag: 'separator',
    val: Separator,
  }
  /**
   * Type 17.
   */
  export interface Container {
    id?: number,
    components: Array<ContainerChild>,
    accentColor?: number,
    spoiler: boolean,
  }
  /**
   * A top-level message component. Without `components-v2` only `action-row` is allowed.
   */
  export type Component = ComponentActionRow | ComponentTextDisplay | ComponentSection | ComponentMediaGallery | ComponentFile | ComponentSeparator | ComponentContainer;
  export interface ComponentActionRow {
    tag: 'action-row',
    val: ActionRow,
  }
  export interface ComponentTextDisplay {
    tag: 'text-display',
    val: TextDisplay,
  }
  export interface ComponentSection {
    tag: 'section',
    val: Section,
  }
  export interface ComponentMediaGallery {
    tag: 'media-gallery',
    val: MediaGallery,
  }
  export interface ComponentFile {
    tag: 'file',
    val: File,
  }
  export interface ComponentSeparator {
    tag: 'separator',
    val: Separator,
  }
  export interface ComponentContainer {
    tag: 'container',
    val: Container,
  }
  /**
   * ---- modals (§8.14) ---------------------------------------------------------------
   * # Variants
   * 
   * ## `"short"`
   * 
   * ## `"paragraph"`
   */
  export type TextInputStyle = "short" | "paragraph";
  /**
   * Type 4.
   */
  export interface TextInput {
    id?: number,
    customId: string,
    style: TextInputStyle,
    minLength?: number,
    maxLength?: number,
    required?: boolean,
    value?: string,
    placeholder?: string,
  }
  /**
   * Type 19.
   */
  export interface FileUpload {
    id?: number,
    customId: string,
    minValues?: number,
    maxValues?: number,
    required?: boolean,
  }
  export interface ChoiceOption {
    label: string,
    value: string,
    description?: string,
  }
  /**
   * Type 21: 2-10 options.
   */
  export interface RadioGroup {
    id?: number,
    customId: string,
    options: Array<ChoiceOption>,
    required?: boolean,
  }
  /**
   * Type 22: 1-10 options.
   */
  export interface CheckboxGroup {
    id?: number,
    customId: string,
    options: Array<ChoiceOption>,
    minValues?: number,
    maxValues?: number,
    required?: boolean,
  }
  /**
   * Type 23.
   */
  export interface Checkbox {
    id?: number,
    customId: string,
    isDefault: boolean,
  }
  export type LabelChild = LabelChildTextInput | LabelChildStringSelect | LabelChildEntitySelect | LabelChildFileUpload | LabelChildRadioGroup | LabelChildCheckboxGroup | LabelChildCheckbox;
  export interface LabelChildTextInput {
    tag: 'text-input',
    val: TextInput,
  }
  export interface LabelChildStringSelect {
    tag: 'string-select',
    val: StringSelect,
  }
  export interface LabelChildEntitySelect {
    tag: 'entity-select',
    val: EntitySelect,
  }
  export interface LabelChildFileUpload {
    tag: 'file-upload',
    val: FileUpload,
  }
  export interface LabelChildRadioGroup {
    tag: 'radio-group',
    val: RadioGroup,
  }
  export interface LabelChildCheckboxGroup {
    tag: 'checkbox-group',
    val: CheckboxGroup,
  }
  export interface LabelChildCheckbox {
    tag: 'checkbox',
    val: Checkbox,
  }
  /**
   * Type 18.
   */
  export interface Label {
    id?: number,
    label: string,
    description?: string,
    component: LabelChild,
  }
  export type ModalItem = ModalItemLabel | ModalItemTextDisplay;
  export interface ModalItemLabel {
    tag: 'label',
    val: Label,
  }
  export interface ModalItemTextDisplay {
    tag: 'text-display',
    val: TextDisplay,
  }
  export interface Modal {
    customId: string,
    title: string,
    components: Array<ModalItem>,
  }
  /**
   * ---- messages (§8.5, §8.14) -------------------------------------------------------
   * Values: 4, 64, 4096, 32768. `LOADING` is host-set only.
   */
  export interface MessageFlags {
    suppressEmbeds?: boolean,
    ephemeral?: boolean,
    suppressNotifications?: boolean,
    componentsV2?: boolean,
  }
  export interface Mentions {
    everyone: boolean,
    members: Array<Id>,
    roles: Array<Id>,
  }
  /**
   * What a bot sends: `message.send`, responses, follow-ups and edits.
   */
  export interface MessageBody {
    content?: string,
    embeds: Array<Embed>,
    components: Array<Component>,
    /**
     * Attachment ids the bot uploaded (`messages.upload`).
     */
    attachments: Array<Id>,
    mentions?: Mentions,
    flags: MessageFlags,
  }
  export interface InteractionMetadata {
    interactionId: Id,
    kind: number,
    name?: string,
    memberId: Id,
  }
  export interface Message {
    messageId: Id,
    channelId: Id,
    sequence: bigint,
    authorId: Id,
    createdAt: Timestamp,
    editedAt?: Timestamp,
    /**
     * Empty when the bot lacks `message_content` (unless it is mentioned), and always in
     * an end-to-end encrypted channel (`channels.encrypted`), as are `embeds` and
     * `components` there.
     */
    content: string,
    embeds: Array<Embed>,
    components: Array<Component>,
    /**
     * Raw flag bits.
     */
    flags: number,
    replyTo?: Id,
    mentions: Mentions,
    attachments: Array<Attachment>,
    interaction?: InteractionMetadata,
  }
  /**
   * A pinned message (`channel.pins`, specification §8.5).
   */
  export interface PinnedMessage {
    /**
     * When it was pinned (ms). Distinct within the channel: the next page of
     * `messages.pins` is `before` the last one's.
     */
    pinnedAt: Timestamp,
    /**
     * The member who pinned it.
     */
    pinnedBy: Id,
    /**
     * The message, as `messages.history` would return it to the bot now.
     */
    message: Message,
  }
  /**
   * ---- application commands (§8.14) -------------------------------------------------
   * Type 1, 2, 3.
   * # Variants
   * 
   * ## `"chat-input"`
   * 
   * ## `"user"`
   * 
   * ## `"message"`
   */
  export type CommandKind = "chat-input" | "user" | "message";
  /**
   * Option types 3-11 (1 and 2 are sub-commands and groups).
   * # Variants
   * 
   * ## `"string"`
   * 
   * ## `"integer"`
   * 
   * ## `"boolean"`
   * 
   * ## `"user"`
   * 
   * ## `"channel"`
   * 
   * ## `"role"`
   * 
   * ## `"mentionable"`
   * 
   * ## `"number"`
   * 
   * ## `"attachment"`
   */
  export type OptionKind = "string" | "integer" | "boolean" | "user" | "channel" | "role" | "mentionable" | "number" | "attachment";
  export type ChoiceValue = ChoiceValueText | ChoiceValueInteger | ChoiceValueNumber;
  export interface ChoiceValueText {
    tag: 'text',
    val: string,
  }
  export interface ChoiceValueInteger {
    tag: 'integer',
    val: bigint,
  }
  export interface ChoiceValueNumber {
    tag: 'number',
    val: number,
  }
  export interface Localized {
    locale: string,
    text: string,
  }
  export interface Choice {
    name: string,
    nameLocalizations: Array<Localized>,
    value: ChoiceValue,
  }
  export interface CommandOption {
    kind: OptionKind,
    name: string,
    nameLocalizations: Array<Localized>,
    description: string,
    descriptionLocalizations: Array<Localized>,
    required: boolean,
    choices: Array<Choice>,
    channelTypes: Array<string>,
    minValue?: number,
    maxValue?: number,
    minLength?: number,
    maxLength?: number,
    autocomplete: boolean,
  }
  /**
   * Type 1.
   */
  export interface SubCommand {
    name: string,
    nameLocalizations: Array<Localized>,
    description: string,
    descriptionLocalizations: Array<Localized>,
    options: Array<CommandOption>,
  }
  /**
   * Type 2.
   */
  export interface SubCommandGroup {
    name: string,
    nameLocalizations: Array<Localized>,
    description: string,
    descriptionLocalizations: Array<Localized>,
    subCommands: Array<SubCommand>,
  }
  export type CommandEntry = CommandEntryValueOption | CommandEntrySubCommand | CommandEntryGroup;
  export interface CommandEntryValueOption {
    tag: 'value-option',
    val: CommandOption,
  }
  export interface CommandEntrySubCommand {
    tag: 'sub-command',
    val: SubCommand,
  }
  export interface CommandEntryGroup {
    tag: 'group',
    val: SubCommandGroup,
  }
  export interface ApplicationCommand {
    kind: CommandKind,
    name: string,
    nameLocalizations: Array<Localized>,
    /**
     * Empty for user and message commands.
     */
    description: string,
    descriptionLocalizations: Array<Localized>,
    options: Array<CommandEntry>,
    /**
     * Bits the invoker needs in the channel. `some(0)`: owner only; `none`: everyone.
     */
    defaultMemberPermissions?: Permissions,
  }
  export interface RegisteredCommand {
    commandId: Id,
    kind: CommandKind,
    name: string,
  }
  /**
   * What `init` returns.
   */
  export interface Registration {
    commands: Array<ApplicationCommand>,
  }
  /**
   * ---- interactions (§8.14) ---------------------------------------------------------
   */
  export type OptionValue = OptionValueText | OptionValueInteger | OptionValueBoolean | OptionValueNumber | OptionValueId;
  export interface OptionValueText {
    tag: 'text',
    val: string,
  }
  export interface OptionValueInteger {
    tag: 'integer',
    val: bigint,
  }
  export interface OptionValueBoolean {
    tag: 'boolean',
    val: boolean,
  }
  export interface OptionValueNumber {
    tag: 'number',
    val: number,
  }
  export interface OptionValueId {
    tag: 'id',
    val: Id,
  }
  /**
   * One option the invoker filled in, with the sub-command path flattened onto the data.
   */
  export interface ReceivedOption {
    name: string,
    kind: OptionKind,
    value: OptionValue,
    focused: boolean,
  }
  export interface Resolved {
    members: Array<Member>,
    roles: Array<Role>,
    channels: Array<Channel>,
    messages: Array<Message>,
    attachments: Array<Attachment>,
  }
  export interface CommandData {
    commandId: Id,
    name: string,
    kind: CommandKind,
    group?: string,
    subCommand?: string,
    options: Array<ReceivedOption>,
    resolved: Resolved,
    /**
     * The member (user commands) or message (message commands) acted on.
     */
    targetId?: Id,
  }
  export interface ComponentData {
    customId: string,
    componentType: number,
    values: Array<string>,
    resolved: Resolved,
  }
  export interface ModalValue {
    id?: number,
    customId: string,
    componentType: number,
    value?: string,
    values: Array<string>,
  }
  export interface ModalData {
    customId: string,
    components: Array<ModalValue>,
    resolved: Resolved,
  }
  export type InteractionData = InteractionDataCommand | InteractionDataComponent | InteractionDataAutocomplete | InteractionDataModalSubmit;
  export interface InteractionDataCommand {
    tag: 'command',
    val: CommandData,
  }
  export interface InteractionDataComponent {
    tag: 'component',
    val: ComponentData,
  }
  export interface InteractionDataAutocomplete {
    tag: 'autocomplete',
    val: CommandData,
  }
  export interface InteractionDataModalSubmit {
    tag: 'modal-submit',
    val: ModalData,
  }
  export interface Interaction {
    interactionId: Id,
    botId: Id,
    channelId: Id,
    /**
     * The invoker.
     */
    member: Member,
    /**
     * The bot's effective permissions in the channel.
     */
    appPermissions: Permissions,
    locale?: string,
    /**
     * For component interactions: the message holding the component.
     */
    message?: Message,
    data: InteractionData,
    createdAt: Timestamp,
  }
  /**
   * Callback types 4-9 (8, the autocomplete result, is the return value of
   * `on-autocomplete`).
   */
  export type Response = ResponseMessage | ResponseDeferredMessage | ResponseDeferredUpdate | ResponseUpdateMessage | ResponseModal;
  /**
   * 4: `CHANNEL_MESSAGE_WITH_SOURCE`.
   */
  export interface ResponseMessage {
    tag: 'message',
    val: MessageBody,
  }
  /**
   * 5: `DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE`; `true` = ephemeral.
   */
  export interface ResponseDeferredMessage {
    tag: 'deferred-message',
    val: boolean,
  }
  /**
   * 6: `DEFERRED_UPDATE_MESSAGE`.
   */
  export interface ResponseDeferredUpdate {
    tag: 'deferred-update',
  }
  /**
   * 7: `UPDATE_MESSAGE`.
   */
  export interface ResponseUpdateMessage {
    tag: 'update-message',
    val: MessageBody,
  }
  /**
   * 9: `MODAL`.
   */
  export interface ResponseModal {
    tag: 'modal',
    val: Modal,
  }
  /**
   * ---- review (§8.13 "Review") -----------------------------------------------------
   * Whether a held message is a new post (`message.send`) or an edit (`message.edit`).
   * # Variants
   * 
   * ## `"post"`
   * 
   * ## `"edit"`
   */
  export type ReviewKind = "post" | "edit";
  /**
   * A member's post or edit the host holds until the review bots decide (`on-review`).
   * Nobody has seen it. The host reviews everyone, moderators and the owner included:
   * a bot that wants to skip someone decides from `author-permissions` or
   * `author-role-ids`.
   */
  export interface ReviewItem {
    kind: ReviewKind,
    channelId: Id,
    /**
     * The id the post will have once published, or the edited message's.
     */
    messageId: Id,
    authorId: Id,
    /**
     * The author's roles, `@everyone` left out.
     */
    authorRoleIds: Array<Id>,
    /**
     * The author's effective permissions in this channel (permissions.md §3), e.g.
     * `MANAGE_MESSAGES` (1 << 18) for a moderator.
     */
    authorPermissions: Permissions,
    /**
     * The text; for an edit, the new text.
     */
    content: string,
    /**
     * The embeds it will show.
     */
    embeds: Array<Embed>,
    /**
     * Its attachments (metadata only; the bytes are not fetched for review).
     */
    attachments: Array<Attachment>,
    /**
     * The community stickers it carries, in order (§8.16; an edit keeps the post's).
     */
    stickerIds: Array<Id>,
    /**
     * The mentions the host will honour.
     */
    mentions: Mentions,
    replyTo?: Id,
    /**
     * For an edit, the text before it; `none` for a post.
     */
    previousContent?: string,
  }
  /**
   * What the host does with a held post or edit.
   */
  export type Verdict = VerdictAllow | VerdictBlock | VerdictFlag;
  /**
   * Publish it (when every review bot allows it).
   */
  export interface VerdictAllow {
    tag: 'allow',
  }
  /**
   * Refuse it: the sender's command fails with `BLOCKED` and this reason (at most 200
   * characters; longer is cut), which only the sender sees. Nothing is published, and
   * the community's audit log notes the block (without the content).
   */
  export interface VerdictBlock {
    tag: 'block',
    val: string,
  }
  /**
   * Publish it, and report it to the community's moderators with this reason (at most
   * 200 characters), the bot as the reporter.
   */
  export interface VerdictFlag {
    tag: 'flag',
    val: string,
  }
  /**
   * ---- audit log (§8.8) -------------------------------------------------------------
   * One changed field of an audit entry; `old` and `new` are JSON.
   */
  export interface AuditChange {
    field: string,
    old: string,
    "new": string,
  }
  /**
   * An audit-log entry (`audit.list`). Never message content or report evidence.
   */
  export interface AuditEntry {
    auditId: Id,
    /**
     * The member who acted; `none` when the host did (a timer's lockdown expiry, say).
     */
    actorId?: Id,
    /**
     * `member.ban`, `message.delete`, `channel.update`, ... (§8.8).
     */
    action: string,
    /**
     * What was acted on: `member`, `channel`, `role`, `message`, `invite`, ...
     */
    targetKind: string,
    /**
     * Its id; the target's JSON when it is not one id.
     */
    targetId?: string,
    at: Timestamp,
    /**
     * The moderator's reason.
     */
    reason?: string,
    changes: Array<AuditChange>,
  }
  /**
   * ---- events (§9.2) ----------------------------------------------------------------
   * The bot's own identity, once its connection is up.
   */
  export interface Ready {
    botId: Id,
    memberId: Id,
    communityId: Id,
  }
  /**
   * A message, and whether it is in a direct-message channel with the bot.
   */
  export interface MessageEvent {
    message: Message,
    isDm: boolean,
  }
  /**
   * An edited message (its new version), whether it is in a DM with the bot, and its text
   * before the edit. `before` is the host's, at edit time, and only for a bot that reads
   * the message whole (capability `message_content`, or a message that is the bot's, names
   * it or is in a DM with it); `none` otherwise.
   */
  export interface MessageUpdate {
    message: Message,
    isDm: boolean,
    before?: string,
  }
  export interface MessageDeleted {
    channelId: Id,
    messageId: Id,
  }
  export interface MessagesDeleted {
    channelId: Id,
    messageIds: Array<Id>,
  }
  export interface Reaction {
    channelId: Id,
    messageId: Id,
    emoji: string,
    memberId: Id,
  }
  export interface MemberRoles {
    memberId: Id,
    roleIds: Array<Id>,
  }
  /**
   * `until` is `none` when the timeout was cleared.
   */
  export interface MemberTimeout {
    memberId: Id,
    until?: Timestamp,
  }
  export interface Typing {
    channelId: Id,
    memberIds: Array<Id>,
  }
  /**
   * A member was banned (`member.ban`). `by` is the member who banned them (`none` when
   * the host did); `reason` is theirs.
   */
  export interface MemberBan {
    memberId: Id,
    by?: Id,
    reason?: string,
  }
  /**
   * A member's ban was lifted (`member.unban`); they may join again through admission.
   */
  export interface MemberUnban {
    memberId: Id,
    by?: Id,
    reason?: string,
  }
  /**
   * A member's voice state: `channel-id` is the voice channel they are in, `none` once they
   * left (a move is a leave, then a join of the new channel). Sent on joins, leaves and
   * mute or deafen changes.
   */
  export interface VoiceStateChange {
    memberId: Id,
    channelId?: Id,
    selfMute: boolean,
    selfDeaf: boolean,
    /**
     * Muted by a moderator (`MUTE_MEMBERS`).
     */
    serverMute: boolean,
    /**
     * Deafened by a moderator (`DEAFEN_MEMBERS`).
     */
    serverDeaf: boolean,
  }
  /**
   * A new invitation (`invite.create`); never its link. `max-uses` is `none` for unlimited.
   */
  export interface Invite {
    inviteId: Id,
    /**
     * The channel it lands in, if any.
     */
    channelId?: Id,
    /**
     * Who created it.
     */
    by?: Id,
    maxUses?: number,
    expiresAt?: Timestamp,
  }
  /**
   * A member joined (or asked to join) through invitation `invite-id`.
   */
  export interface InviteUse {
    inviteId: Id,
    memberId: Id,
  }
  /**
   * "Playing {name}", "Streaming {name}", "Listening to {name}", "Watching {name}",
   * "Competing in {name}", or free text (`custom`) (§10.5).
   * # Variants
   * 
   * ## `"playing"`
   * 
   * ## `"streaming"`
   * 
   * ## `"listening"`
   * 
   * ## `"watching"`
   * 
   * ## `"competing"`
   * 
   * ## `"custom"`
   */
  export type ActivityType = "playing" | "streaming" | "listening" | "watching" | "competing" | "custom";
  /**
   * What a member (or the bot) is doing.
   */
  export interface Activity {
    kind: ActivityType,
    /**
     * 1-128 characters.
     */
    name: string,
    /**
     * <= 128: e.g. the track.
     */
    details?: string,
    /**
     * <= 128: e.g. the artist.
     */
    state?: string,
    /**
     * `streaming` only: an `https://` link (open only after the reader confirms).
     */
    url?: string,
    /**
     * When it started, ms since the epoch.
     */
    startedAt?: Timestamp,
    /**
     * `custom` only: a Unicode emoji.
     */
    emoji?: string,
  }
  /**
   * `status`: `online`, `idle`, `dnd` or `offline` (invisible members look offline).
   */
  export interface Presence {
    memberId: Id,
    status: string,
    activity?: Activity,
  }
  export interface CommunityProfile {
    systemChannelId?: Id,
    defaultSlowmodeS: number,
  }
  export interface RawEvent {
    kind: string,
    json: string,
  }
  /**
   * The events a bot asked for in its manifest (`events`: wire types, groups such as
   * `messages`, `members`, `dms`, or `*`). Anything without a typed case arrives as
   * `other` with the event's JSON body.
   */
  export type Event = EventReady | EventMessageCreated | EventMessageUpdated | EventMessageDeleted | EventMessagesBulkDeleted | EventReactionAdded | EventReactionRemoved | EventMemberJoined | EventMemberUpdated | EventMemberLeft | EventMemberRemoved | EventMemberRolesUpdated | EventMemberTimedOut | EventMemberBanned | EventMemberUnbanned | EventChannelCreated | EventChannelUpdated | EventChannelDeleted | EventRoleCreated | EventRoleUpdated | EventRoleDeleted | EventTypingStarted | EventPresenceUpdated | EventCommunityUpdated | EventCommandUpdated | EventDmCreated | EventDmClosed | EventVoiceStateUpdated | EventInviteCreated | EventInviteUsed | EventOther;
  /**
   * Always delivered first, once the bot's connection is up.
   */
  export interface EventReady {
    tag: 'ready',
    val: Ready,
  }
  /**
   * In an end-to-end encrypted channel (`channels.encrypted`) the message carries
   * metadata only: empty `content`, no embeds or components.
   */
  export interface EventMessageCreated {
    tag: 'message-created',
    val: MessageEvent,
  }
  /**
   * `before` needs the message read whole, as the message itself does; in an encrypted
   * channel it is `none` and the message carries metadata only.
   */
  export interface EventMessageUpdated {
    tag: 'message-updated',
    val: MessageUpdate,
  }
  export interface EventMessageDeleted {
    tag: 'message-deleted',
    val: MessageDeleted,
  }
  export interface EventMessagesBulkDeleted {
    tag: 'messages-bulk-deleted',
    val: MessagesDeleted,
  }
  export interface EventReactionAdded {
    tag: 'reaction-added',
    val: Reaction,
  }
  export interface EventReactionRemoved {
    tag: 'reaction-removed',
    val: Reaction,
  }
  /**
   * Group `members` (capability `members`).
   */
  export interface EventMemberJoined {
    tag: 'member-joined',
    val: Member,
  }
  export interface EventMemberUpdated {
    tag: 'member-updated',
    val: Member,
  }
  export interface EventMemberLeft {
    tag: 'member-left',
    val: Id,
  }
  /**
   * The bot itself was removed; `reason` is `kicked`, `banned`, ...
   */
  export interface EventMemberRemoved {
    tag: 'member-removed',
    val: string,
  }
  export interface EventMemberRolesUpdated {
    tag: 'member-roles-updated',
    val: MemberRoles,
  }
  export interface EventMemberTimedOut {
    tag: 'member-timed-out',
    val: MemberTimeout,
  }
  /**
   * Group `members` (capability `members`); only to a bot holding `BAN_MEMBERS` or
   * `VIEW_AUDIT_LOG`. The member also gets `member-left`.
   */
  export interface EventMemberBanned {
    tag: 'member-banned',
    val: MemberBan,
  }
  export interface EventMemberUnbanned {
    tag: 'member-unbanned',
    val: MemberUnban,
  }
  export interface EventChannelCreated {
    tag: 'channel-created',
    val: Channel,
  }
  export interface EventChannelUpdated {
    tag: 'channel-updated',
    val: Channel,
  }
  export interface EventChannelDeleted {
    tag: 'channel-deleted',
    val: Id,
  }
  export interface EventRoleCreated {
    tag: 'role-created',
    val: Role,
  }
  export interface EventRoleUpdated {
    tag: 'role-updated',
    val: Role,
  }
  export interface EventRoleDeleted {
    tag: 'role-deleted',
    val: Id,
  }
  export interface EventTypingStarted {
    tag: 'typing-started',
    val: Typing,
  }
  /**
   * Group `presence` (capability `presence`).
   */
  export interface EventPresenceUpdated {
    tag: 'presence-updated',
    val: Presence,
  }
  export interface EventCommunityUpdated {
    tag: 'community-updated',
    val: CommunityProfile,
  }
  /**
   * A bot's command list changed; the bot's id.
   */
  export interface EventCommandUpdated {
    tag: 'command-updated',
    val: Id,
  }
  /**
   * Group `dms` (capability `dms`): a DM with the bot was opened, or the bot closed one.
   */
  export interface EventDmCreated {
    tag: 'dm-created',
    val: Channel,
  }
  export interface EventDmClosed {
    tag: 'dm-closed',
    val: Id,
  }
  /**
   * Group `voice`: any member of a voice channel the bot can see.
   */
  export interface EventVoiceStateUpdated {
    tag: 'voice-state-updated',
    val: VoiceStateChange,
  }
  /**
   * Group `invites` (capability `members`); only to a bot holding `MANAGE_INVITES`.
   */
  export interface EventInviteCreated {
    tag: 'invite-created',
    val: Invite,
  }
  export interface EventInviteUsed {
    tag: 'invite-used',
    val: InviteUse,
  }
  export interface EventOther {
    tag: 'other',
    val: RawEvent,
  }
  export type Option<T> = { tag: 'none' } | { tag: 'some', val: T };
}
