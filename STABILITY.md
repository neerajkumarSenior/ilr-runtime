# ILR API Stability Guarantees

## Version Policy

ILR follows [Semantic Versioning 2.0.0](https://semver.org/).

### Current Version: 0.1.0

**Status:** Development / Pre-release

**Stability Level:** Unstable - APIs may change without notice

---

## Stability Levels

### 🟢 Stable (Version 1.0.0+)
- APIs marked as stable will not change in minor versions
- Breaking changes only in major versions
- Backward compatibility guaranteed

### 🟡 Beta (Version 0.x.0)
- APIs are mostly stable but may have minor changes
- Breaking changes possible but with deprecation warnings
- Recommended for testing, not production

### 🔴 Alpha/Dev (Current: 0.1.0)
- APIs are experimental and may change frequently
- No backward compatibility guarantees
- For development and testing only

---

## API Categories

### Core APIs (Target: Stable by v1.0)

#### Normalizers
- `DevanagariNormalizer::normalize_cow()` - ⚠️ Alpha
- `BengaliNormalizer::normalize_cow()` - ⚠️ Alpha
- Other language normalizers - ⚠️ Alpha

**Stability Plan:**
- Method signatures unlikely to change
- Return types (`Cow<'a, str>`) stable
- Implementation may be optimized

#### Tokenizers
- `WordTokenizer` - ⚠️ Alpha
- `SentenceTokenizer` - ⚠️ Alpha

**Stability Plan:**
- Iterator interface stable
- `Cow<'a, str>` return type stable
- Grapheme clustering approach stable

#### Error Types
- `NormalizationError` - ⚠️ Alpha
- `TokenizationError` - ⚠️ Alpha
- `ScriptDetectionError` - ⚠️ Alpha

**Stability Plan:**
- Error variants may expand
- Existing errors will not be removed
- Display messages may change

---

## Deprecation Policy

### When APIs Change

1. **Deprecation Warning:** Old APIs marked as `#[deprecated]`
2. **Migration Guide:** Documentation provided for migration
3. **Grace Period:** At least one minor version before removal
4. **Breaking Changes:** Only in major versions (1.0.0+)

### Current Deprecations

None - project is in early development

---

## Planned Changes (Before 1.0.0)

### Likely to Change
- Internal data structures
- Error message formats
- Benchmark APIs
- Test utilities

### Unlikely to Change
- Normalizer method signatures
- Tokenizer iterator interface
- Cow-based return types
- Error type names
- Script detection logic

---

## Migration Guide (Future)

When breaking changes occur, this section will contain:
- Before/after code examples
- Step-by-step migration instructions
- Compatibility shims if needed

---

## Feature Flags

### Current Flags
- `std` - Standard library support (default)
- `alloc` - Allocator support only
- `serde` - Serialization support

**Stability:** Feature flags themselves are stable, but their implementations may change.

---

## Performance Guarantees

### Current Benchmarks
- Normalization: O(n) time complexity
- Tokenization: O(n) time complexity
- Memory: Zero-allocation for clean text

**Note:** Performance may improve but will not degrade significantly in minor versions.

---

## Testing Requirements

### Before API Stabilization
- 80%+ code coverage
- Integration tests for all workflows
- Performance benchmarks passing
- No memory leaks (valgrind/sanitizers)

### Current Status
- ✅ 52 tests passing
- ⏳ Code coverage: Not measured
- ⏳ Integration tests: Partial
- ✅ Benchmarks: Implemented

---

## Feedback Process

### Reporting Issues
If you encounter:
- Breaking changes without deprecation
- Performance regressions
- Documentation gaps

Please file an issue with:
- Version used
- Expected behavior
- Actual behavior
- Impact assessment

---

## Timeline to 1.0.0

### Phase 1: Core Stabilization (Current)
- ✅ Edge case testing
- ✅ Error handling
- ✅ Benchmarks
- ⏳ API documentation
- ⏳ Integration tests

### Phase 2: Feature Complete
- Phonetic mappings (G2P)
- Stopwords datasets
- Schwa deletion rules
- Test corpora

### Phase 3: Production Ready
- 80%+ test coverage
- Performance optimization
- Security audit
- Documentation complete

### Phase 4: 1.0.0 Release
- API freeze
- Backward compatibility guarantee
- Stable release

**Estimated Timeline:** 2-4 months (depending on resources)

---

## Recommendations

### For Users
- **Current:** Use for development and testing only
- **Pre-1.0:** Pin to specific version in Cargo.toml
- **Post-1.0:** Can use in production with stability guarantees

### For Contributors
- Follow semantic versioning
- Add tests for new features
- Document breaking changes
- Update this file when APIs change

---

## Contact

For questions about API stability:
- Open an issue on GitHub
- Contact maintainers
- Check this document for updates

**Last Updated:** 2026-05-23
**Next Review:** After each minor version release
