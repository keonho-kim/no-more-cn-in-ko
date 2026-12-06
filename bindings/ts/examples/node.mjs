import * as hanja from 'no-more-cn-in-ko';
console.log(await hanja.convert('學校에서 音乐과 娱乐을 설명합니다.'));
// 언어 설정·한자 검사·응답 조립은 앱에서 결정합니다.
const language = 'ko-KR';
const text = '音乐과 娱乐';
const shouldConvert = new Intl.Locale(language).language === 'ko' && /\p{Script=Han}/u.test(text);
console.log(shouldConvert ? await hanja.convert(text) : text);
